use std::path::PathBuf;

use cargo_gpu_install::install::Install;

fn main() -> anyhow::Result<()> {
    let shader_crate = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("shader");

    // Installs (or reuses from cache) the nightly toolchain + rustc_codegen_spirv backend that
    // matches the shader crate's spirv-std version. This is what lets the rest of the workspace
    // build on stable.
    let backend = Install::from_shader_crate(shader_crate.clone())
        .within_build_script()
        .run()?;

    let features = if cfg!(feature = "rect_grid") { vec!["rect_grid".to_string()] } else { vec![] };

    let mut builder = backend
        .to_spirv_builder(shader_crate, "spirv-unknown-vulkan1.2")
        .shader_crate_features(features);
    // Emit `cargo::rustc-env=biosim_rust_shader.spv=<path>` so the app can `env!()` it.
    builder.build_script.env_shader_spv_path = Some(true);
    builder.build()?;

    Ok(())
}
