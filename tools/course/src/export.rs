use std::fmt::Write as _;

use crate::journal::Entry;

/// Serialize entries in lesson order without interpreting the owner's words.
pub fn text(entries: &[Entry]) -> String {
    let mut result = String::new();
    for entry in entries {
        let _ = write!(
            result,
            "Lesson {} · {}\n\n",
            entry.lesson,
            entry.saved_at.date_naive()
        );
        result.push_str(&entry.body);
        result.push_str("\n\n");
    }
    result
}
