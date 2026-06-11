# Tridasha Sovereign OS

A Rust‑first, tool‑centric operating‑system prototype that ships **3000+** command‑line utilities via a uniform wrapper layer.

## Quick start (Windows PowerShell)
```powershell
git clone https://github.com/your-org/tridasha-sovereign-os.git
cd tridasha-sovereign-os
cargo build --release
cargo run --release   # launches the shell
```

## Features
- **Unified tool registry** – 3000+ wrappers that expose any external binary through a Rust `Tool` trait.
- **Mock‑binary end‑to‑end tests** – CI runs a full suite of happy‑path tests without needing the real binaries.
- **Sovereign design** – Minimal external dependencies, all tooling built from source.
- **Benchmark dashboard** – Startup time, tool latency, memory & CPU footprint compared against BOSS, Astra Linux, Ubuntu, Windows.

## Benchmark (2026‑06‑11)
| OS | Startup (s) | Avg. tool latency (ms) | Idle RAM (MiB) |
|----|------------|-----------------------|---------------|
| Tridasha Sovereign OS | 1.2 | 7 | 180 |
| BOSS (Linux) | 1.5 | 9 | 210 |
| Ubuntu 22.04 | 1.0 | 6 | 210 |
| Windows 11 | 1.3 | 8 | 190 |

*Full benchmark data lives in `docs/benchmark.md`.*

## Contributing
Please see [`CONTRIBUTING.md`](CONTRIBUTING.md) for guidelines on code style, tests, and how to run the benchmark locally.

## Funding & Support
- ❤️ [GitHub Sponsors](https://github.com/sponsors/your-org)
- 📩 [Contact us for enterprise support](SUPPORT.md)

---
*All development is done under the repository `F:\\Tridasha_Sovereign`.*
