use std::{
    fs, io,
    path::{Path, PathBuf},
};

fn inputs(path: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    println!("cargo:rerun-if-changed={}", path.display());
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            inputs(&entry?.path(), files)?;
        }
    } else {
        files.push(path.to_owned());
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new("../..");
    let mut files = Vec::new();
    for item in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "crates/core/src",
        "crates/core/Cargo.toml",
        "crates/ui/src",
        "crates/ui/assets",
        "crates/ui/Cargo.toml",
        "crates/render/src",
        "crates/render/assets",
        "crates/render/Cargo.toml",
        "crates/render/build.rs",
    ] {
        inputs(&root.join(item), &mut files)?;
    }
    files.sort();
    let mut hash = blake3::Hasher::new();
    for path in files {
        let name = path
            .strip_prefix(root)?
            .to_string_lossy()
            .replace('\\', "/");
        let contents = fs::read(path)?;
        hash.update(&(name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update(&(contents.len() as u64).to_le_bytes());
        hash.update(&contents);
    }
    println!(
        "cargo:rustc-env=NUVORA_TEMPLATE={}",
        hash.finalize().to_hex()
    );
    Ok(())
}
