use crate::protocol::{self, Query, Result};
use dabadoa_community::decode;
use std::{
    collections::VecDeque,
    fs::{self, File},
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const TIMEOUT: Duration = Duration::from_secs(2);
fn now() -> Result<u128> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis())
}

pub(crate) struct Settings {
    endpoint: SocketAddr,
    query: Query,
    kind: String,
    order: String,
    scale: String,
    offset: String,
}
impl Settings {
    pub(crate) fn parse(fields: &[String]) -> Result<Self> {
        let count = if fields[4] == "float32" { 2 } else { 1 };
        let s = Self {
            endpoint: fields[0].parse()?,
            query: Query {
                unit: fields[1].parse()?,
                function: fields[2].parse()?,
                address: fields[3].parse()?,
                count,
            },
            kind: fields[4].clone(),
            order: fields[5].clone(),
            scale: fields[6].clone(),
            offset: fields[7].clone(),
        };
        s.query.validate()?;
        if s.endpoint.port() == 0
            || s.endpoint.ip().is_unspecified()
            || s.endpoint.ip().is_multicast()
        {
            return Err("specify one PLC IP and nonzero port".into());
        }
        s.convert([0, 0])?;
        Ok(s)
    }
    fn convert(&self, words: [u16; 2]) -> Result<(f64, f64)> {
        let second = if self.query.count == 2 {
            words[1].to_string()
        } else {
            String::new()
        };
        Ok(decode([
            &self.kind,
            &self.order,
            &words[0].to_string(),
            &second,
            &self.scale,
            &self.offset,
        ])?)
    }
}

struct State {
    info: String,
    points: VecDeque<String>,
    sequence: u64,
    errors: u64,
}
impl State {
    fn json(&self) -> String {
        format!(
            r#"{{"info":{},"sequence":{},"errors":{},"points":[{}]}}"#,
            self.info,
            self.sequence,
            self.errors,
            self.points.iter().cloned().collect::<Vec<_>>().join(",")
        )
    }
}
type Shared = Arc<Mutex<State>>;

// No browser-to-device commands. The endpoint and query are set only by local CLI arguments.
fn http(mut stream: TcpStream, state: &Shared) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(1)))?;
    stream.set_write_timeout(Some(Duration::from_secs(1)))?;
    let mut bytes = [0; 4096];
    let mut n = 0;
    while n < bytes.len() {
        let got = stream.read(&mut bytes[n..])?;
        if got == 0 {
            return Ok(());
        }
        n += got;
        if bytes[..n].windows(4).any(|s| s == b"\r\n\r\n") {
            break;
        }
    }
    let request = std::str::from_utf8(&bytes[..n])?;
    let mut lines = request.lines();
    let line = lines.next().unwrap_or("");
    let host = format!("Host: {}", stream.local_addr()?);
    let valid = request.contains("\r\n\r\n")
        && lines
            .take_while(|s| !s.is_empty())
            .any(|s| s.eq_ignore_ascii_case(&host));
    let (code, mime, data) = match (valid, line) {
        (true, "GET / HTTP/1.1") => (
            "200 OK",
            "text/html",
            include_str!("../live.html").to_owned(),
        ),
        (true, "GET /live.js HTTP/1.1") => (
            "200 OK",
            "text/javascript",
            include_str!("../live.js").to_owned(),
        ),
        (true, "GET /live.css HTTP/1.1") => {
            ("200 OK", "text/css", include_str!("../live.css").to_owned())
        }
        (true, "GET /samples HTTP/1.1") => {
            ("200 OK", "application/json", state.lock().unwrap().json())
        }
        _ => ("404 Not Found", "text/plain", "Not found".into()),
    };
    write!(stream,"HTTP/1.1 {code}\r\nContent-Type: {mime}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nCross-Origin-Resource-Policy: same-origin\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'\r\n\r\n{data}",data.len())?;
    Ok(())
}

pub(crate) fn sample(
    s: &Settings,
    connection: &mut Option<TcpStream>,
    tx: u16,
) -> Result<([u16; 2], f64, f64)> {
    if connection.is_none() {
        let socket = TcpStream::connect_timeout(&s.endpoint, TIMEOUT)?;
        socket.set_read_timeout(Some(TIMEOUT))?;
        socket.set_write_timeout(Some(TIMEOUT))?;
        *connection = Some(socket);
    }
    let words = protocol::read(connection.as_mut().unwrap(), tx, s.query)?;
    let (raw, value) = s.convert(words)?;
    Ok((words, raw, value))
}

fn collect(s: Settings, options: &[String], simulation: bool) -> Result<()> {
    if options.len() > 3 {
        return Err("expected optional interval_ms web_port samples".into());
    }
    let ms = options
        .first()
        .map_or("1000", String::as_str)
        .parse::<u64>()?;
    if !(500..=60000).contains(&ms) {
        return Err("interval must be 500..60000 ms".into());
    }
    let port = options
        .get(1)
        .map_or("8790", String::as_str)
        .parse::<u16>()?;
    let limit = options.get(2).map_or("0", String::as_str).parse::<u64>()?;
    let web = TcpListener::bind(("127.0.0.1", port))?;
    let filename = format!("readings-{}-{}.csv", now()?, std::process::id());
    fs::create_dir_all("logs")?;
    let mut log = File::create_new(format!("logs/{filename}"))?;
    writeln!(
        log,
        "unix_ms,sequence,unit,fc,address,type,order,scale,offset,word1,word2,raw,value,status"
    )?;
    let q = s.query;
    // Only validated enums, finite numbers and an internally generated filename enter JSON.
    let scale = s.scale.trim().parse::<f64>()?;
    let offset = s.offset.trim().parse::<f64>()?;
    let info = format!(
        r#"{{"demo":{},"ms":{},"unit":{},"fc":{},"address":{},"kind":"{}","order":"{}","scale":{},"offset":{},"file":"{}"}}"#,
        simulation,
        ms,
        q.unit,
        q.function,
        q.address,
        s.kind.trim(),
        s.order.trim(),
        scale,
        offset,
        filename
    );
    let shared = Arc::new(Mutex::new(State {
        info,
        points: VecDeque::new(),
        sequence: 0,
        errors: 0,
    }));
    println!(
        "Dashboard http://{}/ | logs/{filename} | Ctrl+C to stop",
        web.local_addr()?
    );
    let ui = shared.clone();
    thread::spawn(move || {
        for stream in web.incoming().flatten() {
            let _ = http(stream, &ui);
        }
    });
    let mut conn = None;
    for i in 1u64.. {
        let start = Instant::now();
        let reading = sample(&s, &mut conn, i as u16);
        let time = now()?;
        let prefix = format!(
            "{time},{i},{},{},{},{},{},{scale},{offset}",
            q.unit,
            q.function,
            q.address,
            s.kind.trim(),
            s.order.trim()
        );
        let (point, failed) = match reading {
            Ok(([first, second], raw, value)) => {
                let extra = if q.count == 2 {
                    second.to_string()
                } else {
                    String::new()
                };
                writeln!(log, "{prefix},{first},{extra},{raw},{value},ok")?;
                println!("{time} #{i} raw={raw} value={value}");
                (format!("[{time},{value},{raw}]"), false)
            }
            Err(e) => {
                conn = None;
                writeln!(log, "{prefix},,,,,error")?;
                eprintln!("{time} #{i} {e}");
                (format!("[{time},null,null]"), true)
            }
        };
        log.flush()?;
        {
            let mut view = shared.lock().unwrap();
            view.sequence = i;
            view.errors += u64::from(failed);
            if view.points.len() == 300 {
                view.points.pop_front();
            }
            view.points.push_back(point);
        }
        if limit == i {
            let errors = shared.lock().unwrap().errors;
            if errors > 0 {
                return Err(format!("{errors} of {limit} attempts failed, check the CSV").into());
            }
            break;
        }
        let interval = Duration::from_millis(ms);
        thread::sleep(if failed {
            interval.max(Duration::from_secs(1))
        } else {
            interval.saturating_sub(start.elapsed())
        });
    }
    Ok(())
}
pub fn start(args: &[String]) -> Result<()> {
    match args[0].as_str() {
        "simulate" if args.len() <= 2 => {
            let port = args.get(1).map_or("1502", String::as_str).parse::<u16>()?;
            let listener = TcpListener::bind(("127.0.0.1", port))?;
            println!("Simulator {} | Ctrl+C to stop", listener.local_addr()?);
            protocol::simulate(listener)?;
            Ok(())
        }
        "live" => {
            let listener = TcpListener::bind("127.0.0.1:0")?;
            let endpoint = listener.local_addr()?;
            thread::spawn(move || protocol::simulate(listener));
            let mut fields = vec![endpoint.to_string()];
            fields.extend("1 3 0 uint16 AB 0.1 0".split_whitespace().map(String::from));
            collect(Settings::parse(&fields)?, &args[1..], true)
        }
        "monitor" if args.len() >= 9 => collect(Settings::parse(&args[1..9])?, &args[9..], false),
        _ => Err("see --help for monitor and simulate arguments".into()),
    }
}
