## Dependencies
Just [rustup](https://rustup.rs/). The workspace builds on the stable toolchain pinned in `rust-toolchain.toml`. The shader crate is compiled by rust-gpu, which needs a specific nightly; `app/build.rs` uses cargo-gpu to install that nightly and the rust-gpu backend into a cache on the first build, so the first build takes a few extra minutes.

## Running
Dev mode: `cargo run`
Release mode (much faster): `cargo run --release`

## Profiling
1. Run with profiling: `cargo run --release --features bevy/trace_chrome`
2. View trace at [perfetto](https://ui.perfetto.dev/)
