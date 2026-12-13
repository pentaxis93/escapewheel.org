use chrono::{DateTime, NaiveDate, Utc};
use chrono_tz::Tz;

use crate::edition::{LessonNo, successor};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Place {
    pub revision: i64,
    pub current: Option<Opening>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Opening {
    pub zone: Tz,
    pub number: LessonNo,
    pub opened: NaiveDate,
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Begin(Tz),
    Complete,
    OpenNext,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Command {
    pub revision: i64,
    pub number: LessonNo,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RevisionExhausted;

pub fn may_open(opened: NaiveDate, complete: bool, today: NaiveDate) -> bool {
    complete && today > opened
}

impl Place {
    pub fn transition(
        self,
        command: Command,
        released: &[LessonNo],
        now: DateTime<Utc>,
    ) -> Result<Option<Self>, RevisionExhausted> {
        if command.revision != self.revision {
            return Ok(None);
        }
        let number = command.number;
        let opening = match (self.current, command.action) {
            (None, Action::Begin(zone)) if successor(None, released) == Some(number) => Opening {
                zone,
                number,
                opened: now.with_timezone(&zone).date_naive(),
                complete: false,
            },
            (Some(current), Action::Complete)
                if number == current.number
                    && !current.complete
                    && released.get((number.0.get() - 1) as usize) == Some(&number) =>
            {
                Opening {
                    complete: true,
                    ..current
                }
            }
            (Some(current), Action::OpenNext)
                if successor(Some(current.number), released) == Some(number) =>
            {
                let today = now.with_timezone(&current.zone).date_naive();
                if !may_open(current.opened, current.complete, today) {
                    return Ok(None);
                }
                Opening {
                    number,
                    opened: today,
                    complete: false,
                    ..current
                }
            }
            _ => return Ok(None),
        };
        let revision = self.revision.checked_add(1).ok_or(RevisionExhausted)?;
        Ok(Some(Self {
            revision,
            current: Some(opening),
        }))
    }
}
