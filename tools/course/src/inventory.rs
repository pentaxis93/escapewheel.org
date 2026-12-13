use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::edition::Lesson;

pub const VERSION: u32 = 1;

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    pub version: u32,
    pub source_revision: String,
    pub review_digest: String,
    pub lessons: Vec<Lesson>,
    pub reviewed_inputs: BTreeMap<String, String>,
    pub files: BTreeMap<String, String>,
}
