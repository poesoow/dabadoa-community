//! Loopback-only web workspace. One active session, one TCP client, one CSV.
use crate::{
    monitor::{sample, Settings},
    protocol::{self, Result},
};
use serde_json::{json, Value};
use std::{
    collections::{HashSet, VecDeque},
    fs::{self, File},
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{mpsc, Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

struct Plan {
    tags: Vec<Settings>,
    config: Value,
    period: Duration,
}
fn integer(v: &Value, lo: u64, hi: u64) -> Result<u64> {
    v.as_u64()
        .filter(|x| (lo..=hi).contains(x))
        .ok_or_else(|| "range".into())
}
fn label(v: &Value, empty: bool) -> Result<&str> {
    let s = v.as_str().ok_or("label")?.trim();
    if (!empty && s.is_empty())
        || s.chars().count() > 32
        || s.starts_with(['=', '+', '-', '@'])
        || s.chars().any(|c| c.is_control())
    {
        return Err("label".into());
    }
    Ok(s)
}
impl Plan {
    fn parse(input: &Value, demo: SocketAddr, web: SocketAddr) -> Result<Self> {
        let endpoint = match input["mode"].as_str() {
            Some("demo") => demo,
            Some("tcp") => {
                let ip: Ipv4Addr = input["ip"]
                    .as_str()
                    .ok_or("ip")?
                    .parse()
                    .map_err(|_| "ip")?;
                if !(ip.is_private() || ip == Ipv4Addr::LOCALHOST) || ip.octets()[3] == 255 {
                    return Err("ip".into());
                }
                let addr = SocketAddr::from((ip, integer(&input["port"], 1, 65535)? as u16));
                if addr == web {
                    return Err("ip".into());
                }
                addr
            }
            _ => return Err("mode".into()),
        };
        let unit = integer(&input["unit"], 0, 255)?;
        let ms = integer(&input["ms"], 500, 60000)?;
        let rows = input["tags"]
            .as_array()
            .filter(|t| (1..=16).contains(&t.len()))
            .ok_or("tags")?;
        let mut names = HashSet::new();
        let mut tags = Vec::new();
        let mut normalized = vec![];
        for t in rows {
            let name = label(&t["name"], false)?;
            if !names.insert(name.to_lowercase()) {
                return Err("duplicate".into());
            }
            let suffix = label(&t["suffix"], true)?;
            let fc = integer(&t["fc"], 3, 4)?;
            let address = integer(&t["address"], 0, 65535)?;
            let kind = t["kind"].as_str().ok_or("type")?.trim();
            let order = t["order"].as_str().ok_or("order")?.trim();
            let scale = t["scale"].as_f64().ok_or("scale")?;
            let offset = t["offset"].as_f64().ok_or("offset")?;
            let fields = [
                endpoint.to_string(),
                unit.to_string(),
                fc.to_string(),
                address.to_string(),
                kind.into(),
                order.into(),
                scale.to_string(),
                offset.to_string(),
            ];
            tags.push(Settings::parse(&fields).map_err(|_| "tag")?);
            normalized.push(json!({"name":name,"suffix":suffix,"fc":fc,"address":address,"kind":kind,"order":order,"scale":scale,"offset":offset}));
        }
        let config = json!({"mode":input["mode"],"ip":endpoint.ip().to_string(),"port":endpoint.port(),"unit":unit,"ms":ms,"tags":normalized});
        Ok(Self {
            tags,
            config,
            period: Duration::from_millis(ms),
        })
    }
}

#[derive(Default)]
struct View {
    config: Value,
    file: String,
    history: VecDeque<Value>,
    cycles: u64,
    failures: u64,
    error: bool,
    stop: Option<mpsc::Sender<()>>,
    stopping: bool,
}
type Shared = Arc<Mutex<View>>;
impl View {
    fn snapshot(&self) -> Value {
        json!({"config":self.config,"file":self.file,"cycles":self.cycles,"failures":self.failures,
      "loggingError":self.error,"running":self.stop.is_some(),"stopping":self.stopping,"history":self.history})
    }
}

fn begin(plan: Plan, state: &Shared) -> Result<()> {
    let mut view = state.lock().unwrap();
    if view.stop.is_some() {
        return Err("busy".into());
    }
    let file = format!("tags-{}-{}.csv", now(), std::process::id());
    fs::create_dir_all("logs").map_err(|_| "log")?;
    let mut output = File::create_new(format!("logs/{file}")).map_err(|_| "log")?;
    output.write_all(&[0xef, 0xbb, 0xbf]).map_err(|_| "log")?;
    let mut log = csv::Writer::from_writer(output);
    log.write_record([
        "unix_ms", "cycle", "name", "suffix", "unit", "fc", "address", "type", "order", "scale",
        "offset", "word1", "word2", "raw", "value", "status",
    ])
    .map_err(|_| "log")?;
    log.flush().map_err(|_| "log")?;
    let (tx, rx) = mpsc::channel();
    *view = View {
        config: plan.config.clone(),
        file,
        stop: Some(tx),
        ..View::default()
    };
    let data = state.clone();
    thread::spawn(move || {
        let error = collect(plan, &data, rx, log).is_err();
        let mut v = data.lock().unwrap();
        v.error = error;
        v.stop = None;
        v.stopping = false;
    });
    Ok(())
}

fn collect(
    plan: Plan,
    state: &Shared,
    rx: mpsc::Receiver<()>,
    mut log: csv::Writer<File>,
) -> Result<()> {
    let mut conn = None;
    let mut tx = 0u16;
    for cycle in 1u64.. {
        let start = Instant::now();
        let mut readings = vec![];
        let mut failures = 0;
        let mut offline = false;
        for (i, s) in plan.tags.iter().enumerate() {
            let tag = &plan.config["tags"][i];
            tx = tx.wrapping_add(1);
            let mut values = [String::new(), String::new(), String::new(), String::new()];
            let mut pair = (None, None);
            let status = if offline {
                "skipped"
            } else {
                match sample(s, &mut conn, tx) {
                    Ok(([a, b], raw, value)) => {
                        values = [
                            a.to_string(),
                            if tag["kind"] == "float32" {
                                b.to_string()
                            } else {
                                String::new()
                            },
                            raw.to_string(),
                            value.to_string(),
                        ];
                        pair = (Some(raw), Some(value));
                        "ok"
                    }
                    Err(e) if e.is::<protocol::Exception>() => "exception",
                    Err(e) if e.to_string() == "non-finite value" => "invalid",
                    Err(_) => {
                        conn = None;
                        offline = true;
                        "connection"
                    }
                }
            };
            let time = now();
            if status != "ok" {
                failures += 1;
            }
            readings.push(json!([time, pair.1, pair.0, status]));
            let string = |key: &str| tag[key].as_str().unwrap().to_owned();
            let [w1, w2, raw, value] = values;
            log.write_record([
                time.to_string(),
                cycle.to_string(),
                string("name"),
                string("suffix"),
                plan.config["unit"].to_string(),
                tag["fc"].to_string(),
                tag["address"].to_string(),
                string("kind"),
                string("order"),
                tag["scale"].to_string(),
                tag["offset"].to_string(),
                w1,
                w2,
                raw,
                value,
                status.into(),
            ])?;
        }
        log.flush()?;
        {
            let mut v = state.lock().unwrap();
            if v.history.len() == 300 {
                v.history.pop_front();
            }
            v.history.push_back(Value::Array(readings));
            v.cycles = cycle;
            v.failures += failures;
        }
        let delay = if offline {
            plan.period.max(Duration::from_secs(1))
        } else {
            plan.period.saturating_sub(start.elapsed())
        };
        if !matches!(rx.recv_timeout(delay), Err(mpsc::RecvTimeoutError::Timeout)) {
            break;
        }
    }
    Ok(())
}

fn request(stream: &mut TcpStream, web: SocketAddr) -> Result<(String, Vec<u8>)> {
    let mut bytes = [0u8; 8192];
    let mut n = 0;
    let end = loop {
        let got = stream.read(&mut bytes[n..])?;
        if got == 0 {
            return Err("missing header".into());
        }
        n += got;
        if let Some(at) = bytes[..n].windows(4).position(|s| s == b"\r\n\r\n") {
            break at + 4;
        }
    };
    let head = std::str::from_utf8(&bytes[..end])?;
    let mut lines = head.lines();
    let line = lines.next().ok_or("request")?.to_string();
    let mut host = false;
    let mut origin = false;
    let mut json_type = false;
    let mut length = None;
    for l in lines.filter(|l| !l.is_empty()) {
        let (k, v) = l.split_once(':').ok_or("invalid")?;
        let v = v.trim();
        match k.to_ascii_lowercase().as_str() {
            "host" if v != web.to_string() || host => return Err("host".into()),
            "host" => host = true,
            "origin" if v != format!("http://{web}") || origin => return Err("origin".into()),
            "origin" => origin = true,
            "content-type" => json_type = v == "application/json",
            "content-length" if length.is_none() => length = Some(v.parse::<usize>()?),
            "content-length" | "transfer-encoding" => return Err("length".into()),
            _ => {}
        }
    }
    if !host {
        return Err("host".into());
    }
    let mut body = vec![];
    if line.starts_with("POST ") {
        if !origin || !json_type {
            return Err("origin".into());
        }
        let len = length
            .filter(|v| *v <= 16384 && *v >= n - end)
            .ok_or("length")?;
        body.resize(len, 0);
        body[..n - end].copy_from_slice(&bytes[end..n]);
        stream.read_exact(&mut body[n - end..])?;
    }
    Ok((line, body))
}
fn serve(mut stream: TcpStream, state: &Shared, demo: SocketAddr) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    let web = stream.local_addr()?;
    let (line, body) = request(&mut stream, web).unwrap_or_default();
    let json_type = "application/json";
    let ok = "200 OK";
    let (code, mime, data) = match line.as_str() {
        "GET / HTTP/1.1" => (ok, "text/html", include_str!("../studio.html").to_owned()),
        "GET /studio.css HTTP/1.1" => (ok, "text/css", include_str!("../studio.css").to_owned()),
        "GET /studio.js HTTP/1.1" => (
            ok,
            "text/javascript",
            include_str!("../studio.js").to_owned(),
        ),
        "GET /state HTTP/1.1" => {
            let snapshot = state.lock().unwrap().snapshot();
            (ok, json_type, snapshot.to_string())
        }
        "POST /start HTTP/1.1" => {
            let res = serde_json::from_slice(&body)
                .map_err(|_| "json".into())
                .and_then(|input| Plan::parse(&input, demo, web))
                .and_then(|plan| begin(plan, state));
            match res {
                Ok(()) => (ok, json_type, "{}".into()),
                Err(e) => (
                    "400 Bad Request",
                    json_type,
                    json!({"error":e.to_string()}).to_string(),
                ),
            }
        }
        "POST /stop HTTP/1.1" => {
            let mut v = state.lock().unwrap();
            if let Some(tx) = &v.stop {
                let _ = tx.send(());
                v.stopping = true;
            }
            (ok, json_type, "{}".into())
        }
        _ => ("404 Not Found", "text/plain", "Not found".into()),
    };
    write!(stream,"HTTP/1.1 {code}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nCross-Origin-Resource-Policy: same-origin\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'; form-action 'none'\r\n\r\n{data}",data.len())?;
    Ok(())
}
pub fn start(port: &str) -> Result<()> {
    let demo = TcpListener::bind("127.0.0.1:0")?;
    let addr = demo.local_addr()?;
    thread::spawn(move || protocol::simulate(demo));
    let web = TcpListener::bind(("127.0.0.1", port.parse::<u16>()?))?;
    let state = Shared::default();
    println!("Community http://{}/ | Ctrl+C to exit", web.local_addr()?);
    let web = Arc::new(web);
    let worker = move || -> Result<()> {
        for s in web.incoming() {
            let _ = serve(s?, &state, addr);
        }
        Ok(())
    };
    for _ in 0..3 {
        let job = worker.clone();
        thread::spawn(move || {
            let _ = job();
        });
    }
    worker()
}
