use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct LessonNo(pub NonZeroU32);

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Casting {
    pub seq: u32,
    pub slug: String,
    pub position: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Source {
    Station(Casting),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Lesson {
    pub number: LessonNo,
    pub source: Source,
    #[serde(default)]
    pub starts_new_pass: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EditionError {
    Shortened,
    LessonNumberOverflow,
    LessonNumber { expected: LessonNo, found: LessonNo },
    SourceChanged(LessonNo),
    StationOrder(LessonNo),
    CastingPosition(LessonNo),
    StationNotReady(LessonNo),
}

pub fn successor(open: Option<LessonNo>, released: &[LessonNo]) -> Option<LessonNo> {
    let n = match open {
        None => 1,
        Some(LessonNo(n)) => n.get().checked_add(1)?,
    };
    released
        .get((n - 1) as usize)
        .copied()
        .filter(|id| id.0.get() == n)
}

/// Check the entire candidate before returning any IDs for member progress.
/// Readiness is supplied by the caller for the full selected casting.
pub fn validate_edition(
    previous: &[Lesson],
    lessons: &[Lesson],
    last_station: u32,
    mut station_ready: impl FnMut(&Casting) -> bool,
) -> Result<Vec<LessonNo>, EditionError> {
    if lessons.len() < previous.len() {
        return Err(EditionError::Shortened);
    }

    let mut previous_station = None;
    let mut first_pass = true;
    for (index, lesson) in lessons.iter().enumerate() {
        let expected = u32::try_from(index + 1)
            .ok()
            .and_then(NonZeroU32::new)
            .map(LessonNo)
            .ok_or(EditionError::LessonNumberOverflow)?;
        if lesson.number != expected {
            return Err(EditionError::LessonNumber {
                expected,
                found: lesson.number,
            });
        }
        if let Some(released) = previous.get(index) {
            if released.number != lesson.number {
                return Err(EditionError::LessonNumber {
                    expected,
                    found: released.number,
                });
            }
            if released.source != lesson.source {
                return Err(EditionError::SourceChanged(lesson.number));
            }
        }

        match &lesson.source {
            Source::Station(casting) => {
                let expected_station = match (previous_station, lesson.starts_new_pass) {
                    (None, false) => Some(0),
                    (Some(seq), false) if seq < last_station => Some(seq + 1),
                    (Some(seq), true) if seq == last_station => Some(0),
                    _ => None,
                };
                if expected_station != Some(casting.seq) {
                    return Err(EditionError::StationOrder(lesson.number));
                }
                if lesson.starts_new_pass {
                    first_pass = false;
                }
                if casting.position == 0 || (first_pass && casting.seq < 7 && casting.position != 2)
                {
                    return Err(EditionError::CastingPosition(lesson.number));
                }
                if !station_ready(casting) {
                    return Err(EditionError::StationNotReady(lesson.number));
                }
                previous_station = Some(casting.seq);
            }
        }
    }

    Ok(lessons.iter().map(|lesson| lesson.number).collect())
}
