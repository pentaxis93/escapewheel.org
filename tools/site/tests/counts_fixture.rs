//! The shared fixture for the site's public counts contract.
use site::text::sha256;

const PAGES: &[u8] = include_bytes!("../../frames/fixtures/counts/pages.json");
const SITE: &[u8] = include_bytes!("../../frames/fixtures/counts/site.json");
const MARKDOWN: &[u8] = include_bytes!("../../frames/fixtures/counts/index.md");

#[test]
fn the_shared_counts_files_keep_their_bytes() {
    for (name, bytes, digest) in [
        (
            "pages.json",
            PAGES,
            "842e201d664b4188d8954675a9360207a6e2bf0f0822a7cc6511097bb11e2bc1",
        ),
        (
            "site.json",
            SITE,
            "747ea070149e5617f4cc0e90da4b91725131c25b41610c847bb4f3a1e1aa0886",
        ),
        (
            "index.md",
            MARKDOWN,
            "59e8dad3fbb1c166f02a96603c4c2029ea4409706c66afd1f4050d9691115af8",
        ),
    ] {
        assert_eq!(sha256(bytes), digest, "{name}");
    }
}
