# Third-party notices

The browser calculator uses no external libraries. The Rust CLI uses these crates from Cargo.lock. License choices for the Windows x86-64 build are listed below.

| Crate | Version | License used |
|---|---|---|
| csv | 1.4.0 | [MIT](licenses/csv.txt) |
| csv-core | 0.1.13 | [MIT](licenses/csv-core.txt) |
| memchr | 2.8.4 | [MIT](licenses/memchr.txt) |
| itoa | 1.0.19 | [Apache-2.0](LICENSE) |
| serde_core | 1.0.230 | [Apache-2.0](LICENSE) |
| serde_json | 1.0.157 | [Apache-2.0](LICENSE) |
| zmij | 1.0.23 | [MIT](licenses/zmij.txt) |
| ryu | 1.0.23 | [Apache-2.0](LICENSE) |

Recheck the dependency tree, runtime notices and target toolchain before distributing binaries. No third-party crate sources or compiled executables are bundled in the source archive.
