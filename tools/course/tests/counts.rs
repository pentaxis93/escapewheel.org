use course::edition::LessonNo;
use course::reader::lesson_document;
use serde_json::Value;

#[test]
fn a_lesson_links_to_its_statistics_row_without_javascript() {
    let number = LessonNo(1.try_into().unwrap());
    let body = lesson_document(number, "<h1>Invented lesson</h1>");
    for expected in [
        "href=\"https://escapewheel.org/statistics/#page-course-lessons-1\"",
        "data-counts=\"/counts\" data-addresses=\"/course/lessons/1/\"",
        ">Witnesses</a>",
        "src=\"/course/assets/count.js\"",
    ] {
        assert!(body.contains(expected), "{expected}");
    }
}

#[test]
fn course_counts_share_public_keys_and_have_no_twins() {
    let published: Value = serde_json::from_str(include_str!(
        "../../frames/fixtures/course-counts/pages.json"
    ))
    .unwrap();
    assert_eq!(published["contract"], 1);
    for (path, total) in [("/course/", 1), ("/course/lessons/1/", 3)] {
        let page = &published["pages"][path];
        assert_eq!(page["rotations"], total);
        assert_eq!(page["witnesses"], total);
        assert_eq!(page["twin"]["rotations"], 0);
        assert_eq!(page["twin"]["witnesses"], 0);
    }
}
