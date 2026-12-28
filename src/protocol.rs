//! A single outstanding read request per TCP stream. Only FC03/04 are emitted.
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Debug)]
pub struct Exception(pub u8);
impl std::fmt::Display for Exception {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Modbus exception 0x{:02X}", self.0)
    }
}
impl std::error::Error for Exception {}
#[derive(Debug, Clone, Copy)]
pub struct Query {
    pub unit: u8,
    pub function: u8,
    pub address: u16,
    pub count: u16,
}
impl Query {
    pub fn validate(self) -> Result<()> {
        if !matches!(self.function, 3 | 4)
            || !(1..=2).contains(&self.count)
            || self.address.checked_add(self.count - 1).is_none()
        {
            return Err("expected FC 3/4 and one or two valid register addresses".into());
        }
        Ok(())
    }
}
fn u16at(bytes: &[u8], i: usize) -> u16 {
    u16::from_be_bytes([bytes[i], bytes[i + 1]])
}

fn frame(stream: &mut TcpStream) -> Result<([u8; 7], Vec<u8>)> {
    let mut header = [0; 7];
    stream.read_exact(&mut header)?;
    let len = u16at(&header, 4);
    if u16at(&header, 2) != 0 || !(2..=254).contains(&len) {
        return Err("invalid Modbus TCP header".into());
    }
    let mut pdu = vec![0; usize::from(len) - 1];
    stream.read_exact(&mut pdu)?;
    Ok((header, pdu))
}

pub fn read(stream: &mut TcpStream, tx: u16, q: Query) -> Result<[u16; 2]> {
    q.validate()?;
    let [hi, lo] = tx.to_be_bytes();
    let [a, b] = q.address.to_be_bytes();
    stream.write_all(&[
        hi,
        lo,
        0,
        0,
        0,
        6,
        q.unit,
        q.function,
        a,
        b,
        0,
        q.count as u8,
    ])?;
    let (header, pdu) = frame(stream)?;
    if u16at(&header, 0) != tx || header[6] != q.unit {
        return Err("transaction or unit mismatch".into());
    }
    if pdu.len() == 2 && pdu[0] == (q.function | 0x80) {
        return Err(Exception(pdu[1]).into());
    }
    if pdu.len() != 2 + 2 * usize::from(q.count)
        || pdu[0] != q.function
        || pdu[1] != 2 * q.count as u8
    {
        return Err("invalid function or byte count".into());
    }
    Ok([
        u16at(&pdu, 2),
        if q.count == 2 { u16at(&pdu, 4) } else { 0 },
    ])
}

// The simulator has a deliberately small read-only map shared by both functions.
fn reply(pdu: &[u8], seconds: f64) -> Vec<u8> {
    let fc = pdu[0];
    if !matches!(fc, 3 | 4) {
        return vec![fc | 128, 1];
    }
    if pdu.len() != 5 || !(1..=125).contains(&u16at(pdu, 3)) {
        return vec![fc | 128, 3];
    }
    let start = usize::from(u16at(pdu, 1));
    let end = start + usize::from(u16at(pdu, 3));
    let temp = 253.0 + 19.0 * (seconds / 6.0).sin();
    let bits = (temp as f32 / 10.0).to_bits();
    let words = [
        temp.round() as u16,
        (625.0 + 50.0 * (seconds / 3.0).cos()).round() as u16,
        (bits >> 16) as u16,
        bits as u16,
        (-15i16) as u16,
    ];
    if end > words.len() {
        return vec![fc | 128, 2];
    }
    let mut out = vec![fc, ((end - start) * 2) as u8];
    for v in &words[start..end] {
        out.extend(v.to_be_bytes())
    }
    out
}

fn serve(mut socket: TcpStream, clock: Instant) -> Result<()> {
    socket.set_read_timeout(Some(Duration::from_secs(65)))?;
    socket.set_write_timeout(Some(Duration::from_secs(2)))?;
    loop {
        let (mut h, pdu) = frame(&mut socket)?;
        let data = reply(&pdu, clock.elapsed().as_secs_f64());
        h[4..6].copy_from_slice(&((1 + data.len()) as u16).to_be_bytes());
        socket.write_all(&h)?;
        socket.write_all(&data)?;
    }
}

pub fn simulate(listener: TcpListener) -> io::Result<()> {
    let clock = Instant::now();
    for conn in listener.incoming() {
        // One client at a time. A disconnect releases the simulator for the next run.
        let _ = serve(conn?, clock);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_write_and_bad_addresses() {
        assert_eq!(reply(&[6, 0, 0, 0, 1], 0.), [134, 1]);
        assert_eq!(reply(&[3, 0, 4, 0, 2], 0.), [131, 2]);
        assert_eq!(reply(&[4, 0, 0, 0, 0], 0.), [132, 3]);
        assert_eq!(reply(&[4, 0, 0, 0, 1], 0.), [4, 2, 0, 253]);
        assert_eq!(reply(&[3, 0, 4, 0, 1], 0.), [3, 2, 255, 241]);
    }

    #[test]
    fn validates_wire_response() {
        for (data, ok) in [
            (vec![0, 7, 0, 0, 0, 5, 1, 3, 2, 0, 253], true),
            (vec![0, 6, 0, 0, 0, 5, 1, 3, 2, 0, 253], false),
            (vec![0, 7, 0, 0, 0, 5, 2, 3, 2, 0, 253], false),
            (vec![0, 7, 0, 0, 0, 5, 1, 4, 2, 0, 253], false),
            (vec![0, 7, 0, 0, 0, 5, 1, 3, 4, 0, 253], false),
            (vec![0, 7, 0, 0, 0, 3, 1, 131, 2], false),
            (vec![0, 7, 0, 0, 0, 5, 1, 3], false),
            (vec![0, 7, 0, 0, 255, 255, 1], false),
        ] {
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let mut s = TcpStream::connect(l.local_addr().unwrap()).unwrap();
            let h = std::thread::spawn(move || {
                let mut peer = l.accept().unwrap().0;
                let mut buf = [0; 12];
                peer.read_exact(&mut buf).unwrap();
                assert_eq!(buf, [0, 7, 0, 0, 0, 6, 1, 3, 0, 5, 0, 1]);
                peer.write_all(&data).unwrap();
            });
            let r = read(
                &mut s,
                7,
                Query {
                    unit: 1,
                    function: 3,
                    address: 5,
                    count: 1,
                },
            );
            assert_eq!(r.is_ok(), ok);
            if ok {
                assert_eq!(r.unwrap(), [253, 0]);
            }
            h.join().unwrap();
        }
    }
}
