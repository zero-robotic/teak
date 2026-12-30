use prost_build::{Config, Module};
use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=proto");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut schemas = Vec::new();
    for entry in fs::read_dir("proto")? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "proto") {
            schemas.push(path);
        }
    }
    schemas.sort();

    // Group output by source file while keeping the shared Protobuf package.
    let mut config = Config::new();
    config.enable_type_names();
    let descriptors = config.load_fds(&schemas, &["proto"])?;
    let requests = descriptors
        .file
        .into_iter()
        .map(|file| {
            let stem = file.name().strip_suffix(".proto").unwrap();
            (Module::from_parts([stem.to_owned()]), file)
        })
        .collect();
    let mut includes = Vec::new();
    for (module, code) in config.generate(requests)? {
        let name = module.to_file_name_or("default");
        fs::write(out.join(&name), code)?;
        includes.push(format!("include!({name:?});\n"));
    }
    includes.sort();
    fs::write(out.join("includes.rs"), includes.concat())
}
