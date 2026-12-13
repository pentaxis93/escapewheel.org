use course::export;
use course::journal::{self, Entry};

#[test]
fn the_journal_has_its_own_canonical_lesson_routes() {
    assert_eq!(journal::path_lesson("/journal/1/").unwrap().0.get(), 1);
    assert_eq!(
        journal::path_lesson("/journal/4294967295/")
            .unwrap()
            .0
            .get(),
        u32::MAX
    );
    for path in [
        "/journal/",
        "/journal/0/",
        "/journal/01/",
        "/journal/%31/",
        "/journal/4294967296/",
        "/journal/1",
        "/journal/1/other/",
        "/course/lessons/1/journal/",
    ] {
        assert!(journal::path_lesson(path).is_none());
    }
}

#[test]
fn export_preserves_multiline_unicode_and_plain_text() {
    let entry = |lesson, date: &str, body: &str| Entry {
        lesson,
        saved_at: date.parse().unwrap(),
        revision: 1,
        body: body.to_owned(),
    };
    let entries = [
        entry(1, "2026-12-13T23:10:00Z", "été\n\n雪 & 🌕"),
        entry(3, "2027-01-03T02:10:00Z", "\n<words>\n"),
    ];
    assert_eq!(
        export::text(&entries),
        "Lesson 1 · 2026-12-13\n\nété\n\n雪 & 🌕\n\nLesson 3 · 2027-01-03\n\n\n<words>\n\n\n"
    );
}
