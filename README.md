# DABADOA Community

[![Sponsor POESOOW on GitHub](docs/images/sponsor.svg)](https://github.com/sponsors/poesoow)

[한국어](README.ko.md) · [Sample CSV](examples/registers.csv) · [Apache-2.0](LICENSE)

**Configure one PLC and 1–16 tags in your browser. Compare temperature and pressure on one live chart.** Community 0.3.0 writes CSV locally. No database, account, telemetry or cloud connection is required.

### Explore DABADOA

[Visit DABADOA Cloud](https://dabadoa.com/?lang=en) to explore remote monitoring, or [try the browser demo](https://dabadoa.com/demo/?lang=en) with sample data. Community keeps your readings on your PC.

[Compare two temperature traces on LinkedIn](https://www.linkedin.com/posts/dabadoa-sws-b65a4b458_modbustcp-plc-industrialautomation-ugcPost-7543275278345744384-nskH/) · [Read the Korean PLC tutorials on Naver Blog](https://blog.naver.com/dabadoa)

## Screenshots

**PLC connection and tags** · This example connects to a Modbus TCP simulator on the same PC. Set the address, data type and scale for each tag.

![Local PLC connection settings and four example tags](docs/images/setup-en.png)

**Live trends** · Compare the last 30 cycles on a relative scale per tag. Temp A and Temp B encode the same signal, so their traces can overlap. Cards and the legend show temperatures to one decimal place. CSV files retain the unrounded values.

![Live temperature and pressure readings with four trend series](docs/images/trend-en.png)

## Collect multiple tags in the browser

Install stable Rust with Cargo and run this from the project root. The first build fetches dependencies.

```sh
cargo run --locked -- web
```

1. Open **http://127.0.0.1:8790/** on the same PC. With a Windows build, run `dabadoa-community.exe web`. Use `web 8791` to select another port.
2. Start collection with the built-in simulator and four sample tags. The two temperature traces may overlap because they encode the same signal differently. Click a card to toggle its trace without stopping collection.
3. Select the last 30, 120 or 300 cycles. To compare different units, use the relative scale. Each visible series spans 0–100% of its own displayed range. A constant series sits at 50%. Cards retain engineering values.
4. Stop collection and add a tag called Adjusted pressure. Set bar, FC03, address 1, UINT16, AB, scale 0.01 and offset 2. A raw reading of 659 becomes 8.59 bar. The offset is only an example.
5. To test a separate TCP connection, run the simulator below on port 1502 and select Modbus TCP, 127.0.0.1, port 1502, unit 1. For hardware, replace all examples with approved settings from the device map. Web mode accepts 127.0.0.1 or private IPv4 addresses excluding those ending in .255.

Each cycle (500–60000 ms) reads tags sequentially on one connection. Timestamps can differ and slow devices may extend the cycle. A PLC exception affects only that tag. A transport failure skips the remaining tags and triggers automatic reconnection. Missing values leave gaps in the chart and blank CSV fields. There is no backfill.

Each start creates **logs/tags-*.csv** under the working directory with one row per tag per cycle. Fields include PC time in Unix milliseconds, cycle, name, engineering unit, read and conversion settings, register words, raw and scaled values, and status. Files do not rotate. A logging error stops collection.

Closing the browser keeps acquisition running. Stop in the dashboard, wait for confirmation, then press Ctrl+C in the terminal. The local server has no authentication. Use a trusted PC. Remembering settings stores device details and tags in this browser. Uncheck to clear them.

## Single-tag live demo

Install stable Rust with Cargo. Run from the project root, then open **http://127.0.0.1:8790/** on the same PC. The first build fetches dependencies. The dashboard is embedded in the binary.

```sh
cargo run --locked -- live
```

This starts a loopback PLC and polls its simulated temperature once a second. The dashboard shows the decoded and scaled values, last successful read within the 300-sample buffer, attempt and failure counts, and the latest 30, 120 or 300 attempts. The minimum and maximum exclude failed reads. Switch languages without restarting. Closing the browser does not stop collection. **Press Ctrl+C in the terminal to stop.**

## Run the simulator separately

Run the first command in one terminal and the second in another. The example reads pressure from input registers. Stop the simulator, wait for a gap and restart it to see automatic reconnection.

```sh
cargo run --locked -- simulate 1502
cargo run --locked -- monitor 127.0.0.1:1502 1 4 1 uint16 AB 0.01 0
```

The simulator accepts one TCP client at a time on loopback, echoes the unit ID and exposes the same map for FC03 and FC04. Addresses 0 and 1 hold varying unsigned temperature and pressure counts (×0.1 °C and ×0.01 bar). Addresses 2–3 hold temperature as FLOAT32 ABCD (×1). Address 4 is signed −15. Unsupported functions and invalid addresses return Modbus exceptions.

## Read an authorized PLC

Use the device manual to confirm a permitted polling interval, unit ID, function, zero-based address, type, byte order and scaling. Replace the loopback address in the example with the approved device IP and port. A vendor label such as 40001 may refer to offset 0. Verify it before use. This client implements plain Modbus TCP reads only. Use a trusted network and never use this tool for control or safety decisions.

```text
monitor IP:PORT UNIT FC ADDRESS TYPE ORDER SCALE OFFSET [interval_ms [web_port [attempts]]]
live [interval_ms [web_port [attempts]]]
```

- UNIT 0–255, FC 3 (holding) or 4 (input), address 0–65535. FLOAT32 needs two consecutive words and starts at most at 65534. See the decoding table below.
- Defaults are 1000 ms (500–60000), HTTP port 8790 and continuous operation (0). Port 0 selects an available port. Use the printed 127.0.0.1 URL. The local dashboard has no authentication. Use a trusted PC. A finite run stops the dashboard and returns a failure code if any read failed.
- Each run creates a new **logs/readings-*.csv** in the working directory. Each attempt records Unix milliseconds on the PC, sequence, read settings, words, decoded and scaled values and status. Failed reads leave empty values and break the line. After a failure the client waits at least one second before reconnecting. Missing values are not backfilled. A file error stops logging. There is no automatic rotation. Check available disk space.
- If you see a blank value, check the terminal, device address and register map. To change an occupied web port, try `cargo run --locked -- live 1000 8791`. Live logs and batch input files have different headers.

## First result in the browser

1. Extract the entire source ZIP. Open **index.html** in a modern browser. Keep both JavaScript files and style.css beside it. No build is required.
2. Choose **Pressure 6.25 bar**. Change scale from 0.01 to 0.1 and watch 6.25 become 62.5. Use the sample button to reset.
3. Select **Save result as CSV** to save one numeric result. Switch between English and Korean without losing the inputs.

If your browser restricts local files, run `python -m http.server 8396 --bind 127.0.0.1` in the extracted source directory, open http://127.0.0.1:8396/ and stop with Ctrl+C.

## How to read the examples

| Input words, lowest address first | Type / order | Scale | Offset | Result |
|---|---|---:|---:|---:|
| 253 | uint16 AB | 0.1 | 0 | 25.3 °C |
| 625 | uint16 AB | 0.01 | 0 | 6.25 bar |
| 500 | uint16 AB | 0.1 | −50 | 0 °C |
| 0xFFFF | int16 AB | 1 | 0 | −1 |
| 0x41CC, 0 | float32 ABCD | 1 | 0 | 25.5 |
| 0, 0x41CC | float32 CDAB | 1 | 0 | 25.5 |

Enter decimal words from 0 to 65535 or hex with a 0x prefix. A and B are the high and low bytes of word 1. C and D are the high and low bytes of word 2. Choose AB or BA for a single word. For IEEE 754 binary32 choose ABCD, BADC, CDAB or DCBA. The result is decoded number × scale + offset. Units are examples. Confirm your device map and allow for floating-point rounding.

## Batch conversion with Rust

Use current stable Rust and Cargo. The first build downloads dependencies. Run from the project root.

```sh
cargo run --locked -- demo
cargo run --locked -- decode uint16 AB 253 0.1 0
cargo run --locked -- decode float32 ABCD 0x41CC 0 1 0
cargo run --locked -- csv examples/registers.csv
cargo run --locked -- csv examples/registers.csv results.csv
```

Use a completed UTF-8 CSV with the exact six-column header in the sample. Leave word2 empty for integers. Preview checks the whole file and prints up to ten rows. Add a new output path to save all results. Existing files are never overwritten. Output columns are the 1-based data record, decoded number and scaled value. The output CSV has a different schema from the input. Keep the input unchanged during the two passes. Discard incomplete output on write errors.

For a release build run `cargo build --release --locked`. In Windows PowerShell, try `.\target\release\dabadoa-community.exe demo`.

## Development

Use Node.js 22+ for the JavaScript tests. The calculator itself needs no Node installation.

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
node --test tests/browser.test.js
cargo build --locked
python3 tests/live.py target/debug/dabadoa-community
python3 tests/studio.py target/debug/dabadoa-community
```

Append `3600` to the studio command for four tags over one hour or `1800 --max-tags` for 16 tags (four sets of the example map) over 30 minutes. Both first stop and restart the simulator to test recovery. Runs of 60 seconds or longer retain CSV files in the working directory under logs.

The integration test uses Python 3.10+ and loopback sockets only. On Windows use `python tests/live.py target/debug/dabadoa-community.exe`. Use [synthetic examples](CONTRIBUTING.md) in bug reports. Report sensitive issues [privately](SECURITY.md). Never share real logs or endpoint information.

[Optional DABADOA Cloud demo](https://dabadoa.com/demo/?lang=en) · contact@dabadoa.com

## Support development

If DABADOA Community helped you check a register map or track down a missing reading, you can [sponsor POESOOW on GitHub](https://github.com/sponsors/poesoow). Your support helps me test more PLCs, maintain the project and improve the guides. Sponsorship is optional. All Community features remain free.

## License

Copyright 2026 DABADOA Contributors

Community code is available under [Apache-2.0](LICENSE), including commercial use subject to its terms. See [third-party licenses](THIRD_PARTY.md). The separate cloud service and its source are outside this distribution.
