## Dependencies
Just [rustup](https://rustup.rs/). The workspace builds on the stable toolchain pinned in `rust-toolchain.toml`. The shader crate is compiled by rust-gpu, which needs a specific nightly; `app/build.rs` uses cargo-gpu to install that nightly and the rust-gpu backend into a cache on the first build, so the first build takes a few extra minutes.

## Running
Dev mode: `cargo run`
Release mode (much faster): `cargo run --release`

## Profiling
1. Run with profiling: `cargo run --release --features bevy/trace_chrome`
2. View trace at [perfetto](https://ui.perfetto.dev/)

## Crates

```mermaid
flowchart LR
    app["app<br/>(biosim-rust)<br/>Bevy app"]
    shader["shader<br/>(biosim-rust-shader)<br/>GPU entry points"]
    core["biosim-core<br/>(no_std)<br/>simulation logic"]

    app -- "depends on" --> core
    shader -- "depends on" --> core
    app -. "build.rs<br/>compiles" .-> shader
```

`app` never links against `shader`; it only embeds the SPIR-V that `build.rs` produces from it. `biosim-core` is compiled twice: once for the CPU as part of `app`, and once for the GPU as part of `shader`.

## Compilation

```mermaid
flowchart TD
    subgraph cpu["CPU: cargo build"]
        cpusrc["Rust source<br/>app +<br/>biosim-core"]
        cpumir["MIR"]
        llvmir["LLVM IR"]
        exe["x86-64<br/>machine code<br/>(biosim-rust.exe)"]
        cpusrc -- "rustc frontend<br/>(stable)" --> cpumir
        cpumir -- "rustc LLVM<br/>backend" --> llvmir
        llvmir -- "LLVM" --> exe
    end

    subgraph gpu["GPU: app/build.rs"]
        gpusrc["Rust source<br/>shader +<br/>biosim-core"]
        gpumir["MIR"]
        spv["SPIR-V<br/>(.spv file)"]
        gpusrc -- "rustc frontend<br/>(pinned nightly,<br/>via cargo-gpu)" --> gpumir
        gpumir -- "rust-gpu backend<br/>rustc_codegen_spirv" --> spv
    end

    spv -. "include_bytes!<br/>(embedded)" .-> exe

    subgraph runtime["GPU: at runtime"]
        nagair["naga IR"]
        vkspv["SPIR-V<br/>(for Vulkan)"]
        gpucode["GPU<br/>machine code"]
        nagair -- "naga SPIR-V<br/>backend" --> vkspv
        vkspv -- "GPU driver" --> gpucode
    end

    spv -- "naga SPIR-V<br/>frontend (wgpu)<br/>+ validation" --> nagair
```

Both shaders take the runtime path: the compute shader through `RenderDevice::create_shader_module`, and the fragment shader through Bevy's material pipeline as the `WORLD_SHADER` asset.

