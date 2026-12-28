mod monitor;
mod protocol;
mod studio;
use dabadoa_community::{convert, decode};
use std::{
    env,
    fs::File,
    io::{self, Write},
    process::ExitCode,
};

const HELP: &str = "DABADOA Community | Read-only Modbus TCP
  dabadoa-community web [port]   Multi-tag dashboard (default 8790)
  dabadoa-community live [interval_ms [web_port [samples]]]
  dabadoa-community simulate [port]
  dabadoa-community monitor IP:PORT UNIT 3|4 ADDRESS TYPE ORDER SCALE OFFSET [interval_ms [web_port [samples]]]
  Defaults: 1000 ms, 8790, 0 (continuous). Stop with Ctrl+C.
  dabadoa-community decode uint16 AB 253 0.1 0
  dabadoa-community decode float32 ABCD 0x41CC 0 1 0
  dabadoa-community csv INPUT.csv [NEW.csv]
  dabadoa-community demo
Arguments: type order word1 [word2] scale offset
CSV without an output path prints the first 10 results and validates all rows.";

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("web") if args.len() <= 2 => {
            studio::start(args.get(1).map_or("8790", String::as_str)).map_err(|e| e.to_string())?
        }
        Some("live" | "monitor" | "simulate") => monitor::start(args).map_err(|e| e.to_string())?,
        None | Some("--help" | "-h") => println!("{HELP}"),
        Some("demo") if args.len() == 1 => {
            convert(
                include_bytes!("../examples/registers.csv").as_slice(),
                io::stdout(),
            )?;
        }
        Some("decode") if args.len() == 6 || args.len() == 7 => {
            let n = args.len();
            if (args[1] == "float32") != (n == 7) {
                return Err(HELP.into());
            }
            let (raw, value) = decode([
                &args[1],
                &args[2],
                &args[3],
                if n == 7 { &args[4] } else { "" },
                &args[n - 2],
                &args[n - 1],
            ])?;
            println!("raw={raw} value={value}");
        }
        Some("csv") if args.len() == 3 || args.len() == 2 => {
            let mut input = File::open(&args[1]).map_err(|e| e.to_string())?;
            // Validate before creating a destination. Never overwrite existing files.
            let count = convert(&mut input, io::sink())?;
            use std::io::Seek;
            input.rewind().map_err(|e| e.to_string())?;
            if let Some(path) = args.get(2) {
                let file = File::create_new(path).map_err(|e| e.to_string())?;
                let written =
                    convert(input, file).map_err(|e| format!("incomplete output: {e}"))?;
                eprintln!("{written} records written");
            } else {
                let mut rows = csv::ReaderBuilder::new()
                    .trim(csv::Trim::All)
                    .from_reader(input);
                println!("record,raw,value");
                for (i, r) in rows.records().take(10).enumerate() {
                    let r = r.map_err(|e| e.to_string())?;
                    let (raw, v) = decode(std::array::from_fn(|j| &r[j]))?;
                    println!("{},{raw},{v}", i + 1);
                }
                eprintln!("{count} records validated");
            }
        }
        _ => return Err(HELP.into()),
    }
    io::stdout().flush().map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}
