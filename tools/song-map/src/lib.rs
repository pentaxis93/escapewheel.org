pub mod entry;
pub mod film;
mod map;
pub mod measurement;
mod read;
mod write;
pub use read::{CheckedMap, check_map, write_clock};

pub use write::write_map;

const KEY: &str = include_str!("../key.md");

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn write_atomic(output: &std::path::Path, contents: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(|e| e.to_string())?;
    temp.write_all(contents).map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    temp.persist(output).map_err(|e| e.to_string())?;
    Ok(())
}
