use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("proto");
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    println!("cargo:rerun-if-changed=proto/workspace.proto");
    // protox is a pure-Rust compiler, so no system protoc is required.
    let set = protox::compile(["workspace.proto"], [&root])?;
    let bytes = protox::prost::Message::encode_to_vec(&set);
    buffa_build::Config::new()
        .descriptor_set_bytes(bytes)
        .files(&["workspace.proto"])
        .include_file("workspace_gen.rs")
        .out_dir(out)
        .compile()?;
    Ok(())
}
