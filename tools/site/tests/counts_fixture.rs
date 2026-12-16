//! The shared fixture for the site's public counts contract.
#![allow(clippy::unwrap_used)]

use serde_json::Value;
use site::source::sha256;

const PAGES: &[u8] = include_bytes!("../../frames/fixtures/counts/pages.json");
const SITE: &[u8] = include_bytes!("../../frames/fixtures/counts/site.json");
const MARKDOWN: &[u8] = include_bytes!("../../frames/fixtures/counts/index.md");

#[test]
fn the_shared_counts_files_keep_their_bytes() {
    for (name, bytes, digest) in [
        (
            "pages.json",
            PAGES,
            "842e201d664b4188d8954675a9360207a6e2bf0f0822a7cc6511097bb11e2bc1",
        ),
        (
            "site.json",
            SITE,
            "747ea070149e5617f4cc0e90da4b91725131c25b41610c847bb4f3a1e1aa0886",
        ),
        (
            "index.md",
            MARKDOWN,
            "59e8dad3fbb1c166f02a96603c4c2029ea4409706c66afd1f4050d9691115af8",
        ),
    ] {
        assert_eq!(sha256(bytes), digest, "{name}");
    }
}

fn counts(row: &Value) -> [u64; 2] {
    [
        row["rotations"].as_u64().unwrap(),
        row["witnesses"].as_u64().unwrap(),
    ]
}

fn sum_counts<'a>(rows: impl Iterator<Item = &'a Value>) -> [u64; 2] {
    rows.map(counts).fold(
        [0, 0],
        |[rotations, witnesses], [row_rotations, row_witnesses]| {
            [rotations + row_rotations, witnesses + row_witnesses]
        },
    )
}

#[test]
fn the_counts_fixture_keeps_the_contracts_sums() {
    let pages: Value = serde_json::from_slice(PAGES).unwrap();
    let site: Value = serde_json::from_slice(SITE).unwrap();
    let totals = counts(&site["totals"]);
    let pages_by_address = pages["pages"].as_object().unwrap();
    for (address, page) in pages_by_address {
        let rotations: u64 = page["kinds"]
            .as_object()
            .unwrap()
            .values()
            .map(|count| count.as_u64().unwrap())
            .sum();
        assert_eq!(rotations, counts(page)[0], "{address}");
    }

    let kinds = site["kinds"].as_array().unwrap();
    let rotations = |kind: &Value| kind["rotations"].as_u64().unwrap();
    assert_eq!(kinds.iter().map(rotations).sum::<u64>(), totals[0]);
    assert_eq!(
        kinds
            .iter()
            .filter(|kind| kind["reader"].as_bool().unwrap())
            .map(rotations)
            .sum::<u64>(),
        totals[1]
    );

    let forms = site["forms"].as_array().unwrap();
    let days = site["days"].as_array().unwrap();
    assert_eq!(sum_counts(forms.iter()), totals, "forms");
    assert_eq!(sum_counts(days.iter()), totals, "days");

    let breakdowns = &site["breakdowns"];
    let breakdown_totals = counts(&breakdowns["totals"]);
    let through = breakdowns["through"].as_str().unwrap();
    assert_eq!(
        sum_counts(
            days.iter()
                .filter(|day| day["day"].as_str().unwrap() <= through)
        ),
        breakdown_totals,
        "whole days"
    );
    for (name, rows) in [
        ("sources", &breakdowns["sources"]),
        ("countries", &breakdowns["countries"]["list"]),
        ("languages", &breakdowns["languages"]),
    ] {
        assert_eq!(
            sum_counts(rows.as_array().unwrap().iter()),
            breakdown_totals,
            "{name}"
        );
    }

    assert_eq!(pages["as_of"], site["as_of"], "fixtures from the same run");
    assert_eq!(sum_counts(pages_by_address.values()), totals, "pages");
    let twin_form = forms.iter().find(|row| row["form"] == "twin").unwrap();
    assert_eq!(
        sum_counts(pages_by_address.values().map(|page| &page["twin"])),
        counts(twin_form),
        "page twins"
    );
}

#[test]
fn the_course_requests_agree_with_the_published_page_keys() {
    use std::collections::BTreeMap;

    let requests: Vec<Value> = serde_json::from_str(include_str!(
        "../../frames/fixtures/course-counts/requests.json"
    ))
    .unwrap();
    let extension: Value = serde_json::from_str(include_str!(
        "../../frames/fixtures/course-counts/pages.json"
    ))
    .unwrap();
    let markdown = include_str!("../../frames/fixtures/course-counts/index.md");
    let since = extension["since"].as_str().unwrap();
    let mut admitted: BTreeMap<&str, [u64; 2]> = BTreeMap::new();
    for request in &requests {
        assert_eq!(request["kind"], "human");
        assert_eq!(request.as_object().unwrap().len(), 7);
        if request["at"].as_str().unwrap() < since
            || request["method"] != "GET"
            || !matches!(request["status"].as_u64(), Some(200 | 304))
        {
            continue;
        }
        let path = request["path"].as_str().unwrap();
        let (key, twin) = match (request["host"].as_str().unwrap(), path) {
            ("course.example.org", "/course/" | "/course/lessons/1/") => (path, false),
            ("escapewheel.org", "/practice/index.md") => ("/practice/", true),
            ("escapewheel.org", "/practice/" | "/faces/isobar/" | "/entries/0-isobar/") => {
                (path, false)
            }
            _ => continue,
        };
        let row = admitted.entry(key).or_default();
        row[0] += 1;
        row[1] += u64::from(twin);
    }
    let pages = extension["pages"].as_object().unwrap();
    assert_eq!(pages.len(), admitted.len());
    for (key, [total, twin]) in admitted {
        let row = &pages[key];
        assert_eq!(counts(row), [total, total], "{key}");
        assert_eq!(counts(&row["twin"]), [twin, twin], "{key}");
        assert_eq!(row["kinds"]["human"], total);
        assert!(markdown.contains(&format!(
            "| {key} | {total} | {total} | {total} | 0 | 0 | 0 | 0 | 0 | 0 | {twin} | {twin} |"
        )));
    }
}
