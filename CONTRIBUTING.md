# Contributing Guidelines

We welcome contributions! Please follow these steps:

1. **Fork the repository** and clone your fork.
2. **Create a feature branch** (`git checkout -b my-feature`).
3. **Run the formatter and linter**:
   ```powershell
   cargo fmt -- --check
   cargo clippy -- -D warnings
   ```
4. **Write tests** – add unit tests in `src/` or e2e tests in `tests/e2e/`.
5. **Run the full test suite**:
   ```powershell
   cargo test --all
   ```
6. **Run the benchmark locally** (optional):
   ```powershell
   cargo run --release -p benchmark
   ```
7. **Commit & push** and open a Pull Request.

Please adhere to the **Rust API guidelines** and keep the codebase **Rust‑2018** compatible.
