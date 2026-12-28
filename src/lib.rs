//! Offline decoding. Words are entered in ascending register address order.
use std::io::{Read, Write};

pub const HEADER: [&str; 6] = ["type", "order", "word1", "word2", "scale", "offset"];

fn word(s: &str) -> Result<u16, String> {
    let hex = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"));
    let (digits, radix) = hex.map_or((s, 10), |x| (x, 16));
    if digits.starts_with('+') {
        return Err("unsigned word expected".into());
    }
    u16::from_str_radix(digits, radix).map_err(|_| format!("invalid 16-bit word: {s}"))
}

fn finite(n: f64) -> Result<f64, String> {
    if n.is_finite() {
        Ok(n)
    } else {
        Err("non-finite value".into())
    }
}

fn number(s: &str) -> Result<f64, String> {
    finite(s.parse().map_err(|_| format!("invalid number: {s}"))?)
}

/// Returns the decoded number and its scaled value, in that order.
pub fn decode(fields: [&str; 6]) -> Result<(f64, f64), String> {
    let [kind, order, first, second, scale, offset] = fields.map(str::trim);
    let [a, b] = word(first)?.to_be_bytes();
    let raw = match kind {
        "uint16" | "int16" => {
            if !second.is_empty() {
                return Err("16-bit types need an empty word2".into());
            }
            let bytes = match order {
                "AB" => [a, b],
                "BA" => [b, a],
                _ => return Err("expected AB or BA".into()),
            };
            if kind == "int16" {
                i16::from_be_bytes(bytes) as f64
            } else {
                u16::from_be_bytes(bytes) as f64
            }
        }
        "float32" => {
            let [c, d] = word(second)?.to_be_bytes();
            let bytes = match order {
                "ABCD" => [a, b, c, d],
                "BADC" => [b, a, d, c],
                "CDAB" => [c, d, a, b],
                "DCBA" => [d, c, b, a],
                _ => return Err("expected ABCD, BADC, CDAB or DCBA".into()),
            };
            finite(f32::from_be_bytes(bytes) as f64)?
        }
        _ => return Err("expected uint16, int16 or float32".into()),
    };
    Ok((raw, finite(raw * number(scale)? + number(offset)?)?))
}

/// Output contains numeric results only. Record IDs start at one after the header.
pub fn convert(input: impl Read, output: impl Write) -> Result<usize, String> {
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(input);
    let mut writer = csv::Writer::from_writer(output);
    if !reader
        .headers()
        .map_err(|e| e.to_string())?
        .iter()
        .eq(HEADER)
    {
        return Err(format!("expected CSV header {}", HEADER.join(",")));
    }
    writer
        .write_record(["record", "raw", "value"])
        .map_err(|e| e.to_string())?;
    let mut count = 0;
    for (index, row) in reader.records().enumerate() {
        let row = row.map_err(|e| e.to_string())?;
        count = index + 1;
        let (raw, value) =
            decode(std::array::from_fn(|i| &row[i])).map_err(|e| format!("record {count}: {e}"))?;
        writer
            .serialize((count, raw, value))
            .map_err(|e| e.to_string())?;
    }
    if count == 0 {
        return Err("no data records".into());
    }
    writer.flush().map_err(|e| e.to_string())?;
    Ok(count)
}
