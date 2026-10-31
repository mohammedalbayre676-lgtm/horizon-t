# Blockers and Mitigations

| Issue ID | Subsystem | Description | Impact | Mitigation / Status |
|---|---|---|---|---|
| **BLK-001** | Toolchain | User profile path contains non-ASCII characters (`C:\Users\ستوديو طيبة\`), causing default rustup download temp rename collision (os error 2). | Initial rustup download failed. | Mitigated by configuring `RUSTUP_HOME=C:\Rust\.rustup` and `CARGO_HOME=C:\Rust\.cargo`. |
| **BLK-002** | Linker | Host system lacks Visual Studio MSVC C++ Build Tools (`cl.exe`, `link.exe`). | MSVC toolchain cannot link binaries without linker. | Mitigation in progress: Configure LLVM/MinGW or `rust-lld` as linker. |
