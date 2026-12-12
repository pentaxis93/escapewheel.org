pub mod album;
pub mod archive;

/// Check metadata obtained without following links. On Unix reject a
/// second name for the same file, which could be in the public tree.
pub fn regular_input(metadata: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.nlink() != 1 {
            return false;
        }
    }
    metadata.is_file()
}
