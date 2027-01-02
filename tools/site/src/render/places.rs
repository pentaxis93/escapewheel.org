//! Where things stand in the Wheel: its stations in the Map's order, and the
//! workings at each, as listings name them.

use crate::entry::Entry;
use crate::html::escape;
use crate::piece::{Piece, link, text};
use crate::wheel::{Part, Pass, Station};

/// Where a station stands.
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    pub part: &'a Part,
    pub pass: &'a Pass,
    pub station: &'a Station,
}

impl Place<'_> {
    /// The place by name, as a page's foot gives it: the part and the pass by
    /// its short name, as `The Hub · Pass 1`.
    pub(super) fn name(&self) -> String {
        format!("{} · {}", self.part.label, self.pass.short())
    }

    /// The station by its number and name, as `№ 14 Suññatā`.
    pub(super) fn title(&self) -> String {
        format!("№ {} {}", self.station.number, self.station.name)
    }

    /// The same, its number apart.
    pub(super) fn numbered(&self) -> Piece {
        numbered(&format!("№ {}", self.station.number), &self.station.name)
    }

    /// The address of the station's place on its part's page.
    pub(super) fn bookmark(&self) -> String {
        format!("{}#{}", self.part.path(), self.station.slug())
    }

    /// The address of the station's page, or, where it has none, its bookmark.
    pub(super) fn page(&self) -> String {
        self.station.page().unwrap_or_else(|| self.bookmark())
    }

    /// The station by its number and name, leading to its place.
    pub(super) fn linked(&self) -> Piece {
        link(&self.title(), &self.bookmark())
    }
}

/// Every station's place, in the Map's order.
pub(super) fn places(parts: &[Part]) -> impl Iterator<Item = Place<'_>> {
    let passes = parts
        .iter()
        .flat_map(|part| part.passes.iter().map(move |pass| (part, pass)));
    passes.flat_map(|(part, pass)| {
        let stations = pass.stations.iter();
        stations.map(move |station| Place {
            part,
            pass,
            station,
        })
    })
}

/// The place of the station whose face is `face`.
pub(super) fn place<'a>(parts: &'a [Part], face: &str) -> Option<Place<'a>> {
    places(parts).find(|place| place.station.faces.iter().any(|f| f == face))
}

/// The entries of the faces a station lists, in casting order.
pub(super) fn entries_of<'a>(station: &Station, entries: &'a [Entry]) -> Vec<&'a Entry> {
    let of = |face: &String| entries.iter().find(|e| e.face() == Some(face));
    station.faces.iter().filter_map(of).collect()
}

/// The entries whose faces have stations: those before the first face with
/// none, since the check hands the entries in the Wheel's order with those
/// faces last.
fn stationed(entries: &[Entry]) -> &[Entry] {
    &entries[..entries.partition_point(|e| e.apart.is_none())]
}

/// The path and the walk of songs: the stationed faces. A working that
/// answers stands on neither, so that no page of the face it answers, or of
/// another, changes by its coming.
pub(super) fn walked(entries: &[Entry]) -> impl Iterator<Item = &Entry> {
    stationed(entries)
        .iter()
        .filter(|entry| entry.face().is_some())
}

/// The workings the Wheel's pages show: all of them or, once the first
/// sequence has its page, those cast after it, and of the answers those to a
/// face among them.
pub(super) fn current(entries: &[Entry], active: bool) -> Vec<Entry> {
    let first = |entry: &Entry| {
        entry.in_first_sequence()
            || entry
                .answered
                .as_deref()
                .is_some_and(Entry::in_first_sequence)
    };
    let shown = entries.iter().filter(|entry| !(active && first(entry)));
    shown.cloned().collect()
}

/// The last cast of these workings.
pub(super) fn latest(entries: &[Entry]) -> Option<&Entry> {
    entries.iter().max_by_key(|entry| entry.thread)
}

/// The last cast of the workings that have a station, with its place: where
/// the dial's hand stands.
pub(super) fn standing<'a>(
    parts: &'a [Part],
    entries: &'a [Entry],
) -> Option<(&'a Entry, Place<'a>)> {
    let entry = latest(stationed(entries))?;
    Some((entry, place(parts, entry.pictured())?))
}

/// The working that answers `face`, where one does.
pub(super) fn answer_to<'a>(entries: &'a [Entry], face: &str) -> Option<&'a Entry> {
    let mut answers = entries.iter().filter(|entry| entry.face().is_none());
    answers.find(|entry| entry.pictured() == face)
}

/// A working by its number in the Thread and its name, as `#12 Perfusion`.
pub(super) fn title(entry: &Entry) -> String {
    format!("#{} {}", entry.thread, entry.name)
}

/// The same, its number apart.
pub(super) fn titled(entry: &Entry) -> Piece {
    numbered(&format!("#{}", entry.thread), &entry.name)
}

/// A number, in its own span, and the name it goes with.
fn numbered(number: &str, name: &str) -> Piece {
    Piece {
        html: format!("<span class=\"number\">{number}</span> {}", escape(name)),
        md: format!("{number} {}", text(name).md),
    }
}

/// A working by its number and name, leading to its page.
pub(super) fn linked(entry: &Entry) -> Piece {
    link(&title(entry), &entry.path())
}

/// A working that answers, as a listing gives it under the face it answers:
/// the mark of a song, and the working.
pub(super) fn answer(answer: &Entry) -> Piece {
    let mark = Piece {
        html: "<span class=\"song-mark\" role=\"img\" aria-label=\"Song\">♪</span> ".to_owned(),
        md: "♪ ".to_owned(),
    };
    mark + linked(answer)
}

/// An entry's name as a listing in the Wheel's order gives it: its station
/// and then the working, each with its number, as `№ 1 Strength · #14 Marrow`;
/// a face with no station by its own alone, as `#10 Unison`.
pub(super) fn named(entry: &Entry, parts: &[Part]) -> Piece {
    match place(parts, entry.pictured()) {
        Some(place) => place.numbered() + " · " + titled(entry),
        None => titled(entry),
    }
}

/// The same as plain words.
pub(super) fn name(entry: &Entry, parts: &[Part]) -> String {
    match place(parts, entry.pictured()) {
        Some(place) => format!("{} · {}", place.title(), title(entry)),
        None => title(entry),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::example::{answer, face};

    #[test]
    fn once_the_first_sequence_has_its_page_its_workings_and_their_answers_are_not_current() {
        let entries = [
            face(1, "old"),
            answer(35, "old-answer", 1, "old"),
            face(33, "new"),
            answer(34, "new-answer", 33, "new"),
        ];
        let slugs = |active| {
            let current = current(&entries, active).into_iter();
            current.map(|e| e.slug).collect::<Vec<_>>()
        };
        assert_eq!(slugs(true), ["new", "new-answer"]);
        assert_eq!(slugs(false).len(), 4);
        assert_eq!(latest(&current(&entries, true)).unwrap().slug, "new-answer");
    }
}
