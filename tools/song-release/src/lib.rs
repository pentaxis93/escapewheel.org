pub mod entry;
pub mod feed;
pub mod frame;
pub mod google;
pub mod ledger;
pub mod package;
pub mod ports;
pub mod settings;
pub mod time;
pub mod working;

/// Why a song waits: the check's ledger key and one line for the Mayor.
#[derive(Debug)]
pub struct Wait {
    pub check: &'static str,
    pub why: String,
}
