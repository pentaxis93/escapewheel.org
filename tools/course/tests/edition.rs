use course::edition::{
    Casting, EditionError, Lesson, LessonNo, Source, successor, validate_edition,
};

fn number(value: u32) -> LessonNo {
    LessonNo(value.try_into().unwrap())
}

fn station_lesson(lesson: u32, station: u32, position: usize) -> Lesson {
    Lesson {
        number: number(lesson),
        source: Source::Station(Casting {
            seq: station,
            slug: format!("{station}-example-{position}"),
            position,
        }),
        starts_new_pass: false,
    }
}

fn first_eight() -> Vec<Lesson> {
    (0..8)
        .map(|station| station_lesson(station + 1, station, if station < 7 { 2 } else { 1 }))
        .collect()
}

#[test]
fn an_append_keeps_the_same_predecessor() {
    let ids: Vec<_> = (1_u32..=8)
        .map(|n| LessonNo(n.try_into().unwrap()))
        .collect();
    assert_eq!(successor(None, &ids), Some(ids[0]));
    assert_eq!(successor(Some(ids[6]), &ids[..7]), None);
    assert_eq!(successor(Some(ids[6]), &ids), Some(ids[7]));
    assert_eq!(successor(Some(ids[6]), &[ids[7]]), None);
}

#[test]
fn an_append_validates_the_first_eight_released_ids() {
    let lessons = first_eight();
    let ids: Vec<_> = (1..=8).map(number).collect();
    assert_eq!(
        validate_edition(&lessons[..7], &lessons, 57, |_| true),
        Ok(ids)
    );
}

#[test]
fn a_correction_keeps_released_numbers_and_sources() {
    let initial = first_eight();
    let corrected = initial.clone();
    assert_eq!(
        validate_edition(&initial, &corrected, 57, |_| true),
        Ok((1..=8).map(number).collect())
    );
}

#[test]
fn a_release_cannot_shorten_the_previous_prefix() {
    let lessons = first_eight();
    assert_eq!(
        validate_edition(&lessons, &lessons[..7], 57, |_| true),
        Err(EditionError::Shortened)
    );
}

#[test]
fn a_release_rejects_gapped_duplicate_and_reordered_numbers() {
    for invalid in [number(1), number(3), number(4)] {
        let mut lessons = first_eight();
        lessons[1].number = invalid;
        assert_eq!(
            validate_edition(&[], &lessons, 57, |_| true),
            Err(EditionError::LessonNumber {
                expected: number(2),
                found: invalid,
            })
        );
    }
    let mut reordered = first_eight();
    reordered.swap(0, 1);
    assert_eq!(
        validate_edition(&[], &reordered, 57, |_| true),
        Err(EditionError::LessonNumber {
            expected: number(1),
            found: number(2),
        })
    );
}

#[test]
fn a_release_cannot_swap_a_released_casting() {
    let previous = first_eight();
    let mut changed = previous.clone();
    let Source::Station(casting) = &mut changed[0].source;
    casting.slug = "0-a-different-example".into();
    assert_eq!(
        validate_edition(&previous, &changed, 57, |_| true),
        Err(EditionError::SourceChanged(number(1)))
    );
}

#[test]
fn a_station_must_be_the_next_numbered_station() {
    let mut lessons = first_eight();
    lessons[7] = station_lesson(8, 8, 1);
    assert_eq!(
        validate_edition(&[], &lessons, 57, |_| true),
        Err(EditionError::StationOrder(number(8)))
    );
}

#[test]
fn the_first_seven_require_the_second_castings() {
    for index in 0..7 {
        let mut lessons = first_eight();
        let Source::Station(casting) = &mut lessons[index].source;
        casting.position = 1;
        assert_eq!(
            validate_edition(&[], &lessons, 57, |_| true),
            Err(EditionError::CastingPosition(lessons[index].number))
        );
    }
}

#[test]
fn an_unready_station_prevents_the_edition_from_releasing() {
    let lessons = first_eight();
    assert_eq!(
        validate_edition(&[], &lessons, 57, |casting| casting.seq != 7),
        Err(EditionError::StationNotReady(number(8)))
    );
}

#[test]
fn a_new_pass_requires_explicit_intent_at_the_end() {
    let previous = first_eight();
    let mut lessons = previous.clone();
    lessons.push(station_lesson(9, 0, 1));
    assert_eq!(
        validate_edition(&previous, &lessons, 7, |_| true),
        Err(EditionError::StationOrder(number(9)))
    );
    lessons[8].starts_new_pass = true;
    assert_eq!(
        validate_edition(&previous, &lessons, 57, |_| true),
        Err(EditionError::StationOrder(number(9)))
    );
    assert_eq!(
        validate_edition(&previous, &lessons, 7, |_| true),
        Ok((1..=9).map(number).collect())
    );
}

#[test]
fn published_source_kinds_must_be_known() {
    assert!(serde_json::from_str::<Source>(r#"{"kind":"module"}"#).is_err());
    let source = station_lesson(1, 0, 2).source;
    let encoded = serde_json::to_string(&source).unwrap();
    assert_eq!(serde_json::from_str::<Source>(&encoded).unwrap(), source);
}

#[test]
fn lesson_numbers_persist_as_positive_bounded_integers() {
    assert_eq!(serde_json::to_string(&number(8)).unwrap(), "8");
    assert_eq!(serde_json::from_str::<LessonNo>("8").unwrap(), number(8));
    assert!(serde_json::from_str::<LessonNo>("0").is_err());
    assert!(serde_json::from_str::<LessonNo>("4294967296").is_err());
    assert_eq!(successor(Some(number(u32::MAX)), &[]), None);
}
