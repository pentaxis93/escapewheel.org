use std::process::Command;

use course::edition::LessonNo;
use course::http::{LessonRead, authorize_lesson_read};
use course::media::byte_range;
use course::place::{Opening, Place};
use course::reader::next_boundary;
use course::store::Access;

#[test]
fn the_reader_command_is_available_and_requires_an_action() {
    let Some(executable) = option_env!("CARGO_BIN_EXE_course") else {
        panic!("the course service binary must provide the reader entry point");
    };
    let output = Command::new(executable)
        .output()
        .expect("the course binary should start");

    assert_eq!(output.status.code(), Some(2));
    let usage = String::from_utf8_lossy(&output.stderr);
    for command in ["serve", "migrate", "worker", "activate"] {
        assert!(usage.contains(command), "usage omitted {command}");
    }
}

#[test]
fn an_authenticated_member_cannot_read_lesson_two_or_its_video_before_begin() {
    let lesson_two = LessonNo(2.try_into().unwrap());
    let released = [LessonNo(1.try_into().unwrap()), lesson_two];
    let opened = Access::Available(Place {
        revision: 3,
        current: Some(Opening {
            zone: chrono_tz::UTC,
            number: lesson_two,
            opened: "2026-12-15".parse().unwrap(),
            complete: false,
        }),
    });

    for (path, video) in [
        ("/course/lessons/2/", false),
        ("/course/lessons/2/video.mp4", true),
    ] {
        assert_eq!(
            authorize_lesson_read(path, Access::Available(Place::default()), &released),
            LessonRead::Forbidden
        );
        assert_eq!(
            authorize_lesson_read(path, opened, &released),
            LessonRead::Allowed {
                number: lesson_two,
                video
            }
        );
        assert_eq!(
            authorize_lesson_read(path, Access::SignedOut, &released),
            LessonRead::SignIn
        );
    }
    for path in [
        "/course/lessons/02/",
        "/course/lessons/3/",
        "/course/lessons/2/other.mp4",
    ] {
        assert_eq!(
            authorize_lesson_read(path, opened, &released),
            LessonRead::Missing
        );
    }
}

#[test]
fn video_ranges_include_the_last_byte_and_reject_unusable_offsets() {
    assert_eq!(byte_range("bytes=1-3", 5), Some((1, 3)));
    assert_eq!(byte_range("bytes=3-", 5), Some((3, 4)));
    assert_eq!(byte_range("bytes=-2", 5), Some((3, 4)));
    assert_eq!(byte_range("bytes=3-20", 5), Some((3, 4)));
    assert_eq!(byte_range("bytes=5-6", 5), None);
    assert_eq!(byte_range("bytes=-0", 5), None);
    assert_eq!(byte_range("bytes=3-1", 5), None);
    assert_eq!(byte_range("bytes=1-2,4-4", 5), None);
}

#[test]
fn the_next_boundary_follows_the_named_zones_real_midnight() {
    for (zone, before, boundary) in [
        (
            chrono_tz::America::New_York,
            "2026-03-08T05:30:00Z",
            "2026-03-09T04:00:00Z",
        ),
        (
            chrono_tz::America::New_York,
            "2026-11-01T04:30:00Z",
            "2026-11-02T05:00:00Z",
        ),
        (
            chrono_tz::America::Sao_Paulo,
            "2018-11-04T02:59:59Z",
            "2018-11-04T03:00:00Z",
        ),
        (
            chrono_tz::Pacific::Apia,
            "2011-12-30T09:59:59Z",
            "2011-12-30T10:00:00Z",
        ),
    ] {
        assert_eq!(
            next_boundary(before.parse().unwrap(), zone),
            Some(boundary.parse().unwrap())
        );
    }
}
