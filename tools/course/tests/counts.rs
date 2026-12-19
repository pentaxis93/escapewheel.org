use course::edition::LessonNo;
use course::reader::lesson_document;
use serde_json::Value;

#[test]
fn a_lesson_shows_no_count_as_the_site_s_pages_do() {
    let number = LessonNo(1.try_into().unwrap());
    let body = lesson_document(number, "<h1>Invented lesson</h1>");
    for absent in ["Witnesses", "class=\"count\"", "count.js", "data-counts"] {
        assert!(!body.contains(absent), "{absent}");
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
