//! The measures on synthetic drawings with known differences, offsets and
//! phases: each measure finds what it should, and the fit recovers what was
//! set. No test uses a real face.

use std::collections::BTreeMap;

use face_measure::compare::Comparer;
use face_measure::face::FaceXml;
use face_measure::image::Image;
use face_measure::measures::{self, Capture};
use face_measure::render::{Draw, Frame};

/// The made-up face's XML: element 2 is a dot moved by the clock, element 4
/// a bar breathing on a 4 s Animation (element 6).
const XML: &str = r##"<WatchFace width="64" height="64">
  <Scene backgroundColor="#FF000000">
    <PartDraw name="dot" x="0" y="0" width="64" height="64">
      <Transform target="angle" value="[SECOND_MILLISECOND] * 180"/>
    </PartDraw>
    <PartDraw name="bar" x="0" y="0" width="64" height="64">
      <Transform target="width" value="20"><Animation duration="4" repeat="-1"/></Transform>
      <Rectangle><Fill color="#FFFF0000"/></Rectangle>
    </PartDraw>
  </Scene>
</WatchFace>"##;

const DOT: usize = 2;
const BAR: usize = 4;
const ANIMATION: usize = 6;

/// Draws the made-up face: the dot circles every two seconds by the clock;
/// the bar's length follows the timeline's 4 s loop. `ink` shifts the bar's
/// red, and `ambient` turns the bar grey, as a face's always-on look would.
struct Synthetic {
    ink: u8,
}

impl Draw for Synthetic {
    fn draw(&mut self, f: &Frame) -> Result<Image, String> {
        let mut img = Image::new(64, 64);
        for y in 0..64 {
            for x in 0..64 {
                img.set(x, y, [0, 0, 0, 255]);
            }
        }
        let keep = |i: usize| !f.remove.contains(&i);
        if keep(DOT) && f.only_animation.is_none() {
            let angle = (f.t / 2_000.0).fract() * std::f64::consts::TAU;
            let (cx, cy) = (32.0 + 20.0 * angle.sin(), 32.0 - 20.0 * angle.cos());
            for y in 0..64 {
                for x in 0..64 {
                    if (x as f64 - cx).powi(2) + (y as f64 - cy).powi(2) <= 25.0 {
                        img.set(x, y, [255, 255, 255, 255]);
                    }
                }
            }
        }
        if keep(BAR) {
            let phase = (f.elapsed / 4000.0).fract();
            let len = 4 + (phase * 20.0) as usize;
            let colour = if f.ambient {
                [128, 128, 128, 255]
            } else {
                [255 - self.ink, 0, 0, 255]
            };
            for x in 22..22 + len {
                for y in 40..43 {
                    img.set(x, y, colour);
                }
            }
        }
        Ok(img)
    }
}

const T: f64 = 1_795_566_849_120.0;

fn capture(name: &str, t: f64, elapsed: f64, bracket: (f64, f64), ambient: bool) -> Capture {
    let image = Synthetic { ink: 0 }
        .draw(&Frame {
            t,
            elapsed,
            ambient,
            ..Frame::default()
        })
        .unwrap();
    Capture {
        name: name.into(),
        image,
        bracket,
        ambient,
    }
}

#[test]
fn the_face_xml_names_the_dot_the_bar_and_the_animation() {
    let face = FaceXml::parse(XML).unwrap();
    let moving: Vec<usize> = face.moving.iter().map(|m| m.index).collect();
    assert_eq!(moving, [DOT, BAR]);
    assert_eq!(face.animations[0].index, ANIMATION);
    assert_eq!(face.loop_span(), 4000.0);
}

#[test]
fn stills_fit_the_instant_and_phase_and_find_no_difference() {
    let face = FaceXml::parse(XML).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cmp = Comparer::new(64, 64);
    let captures = [
        capture("interactive-01", T, 2_600.0, (T - 90.0, T + 50.0), false),
        capture(
            "ambient-01",
            T + 7_000.0,
            1_000.0,
            (T + 6_950.0, T + 7_040.0),
            true,
        ),
    ];
    let r = measures::stills(
        &mut Synthetic { ink: 0 },
        &mut cmp,
        &face,
        &captures,
        &BTreeMap::new(),
        dir.path(),
    )
    .unwrap()
    .stills;
    for s in &r {
        assert!(s.residual < 0.5, "{}: residual {}", s.name, s.residual);
        assert!(s.m1_share < 0.01, "{}: M1 {}", s.name, s.m1_share);
        let truth_mid = (s.bracket_ms.0 + s.bracket_ms.1) / 2.0;
        assert!((s.bracket_ms.0 + s.offset_ms - truth_mid).abs() < 200.0);
        assert!(s.elements.iter().all(|e| e.area > 0), "{:?}", s.elements);
    }
    assert!(dir.path().join("browser-interactive-01.png").exists());
    assert!(dir.path().join("difference-ambient-01.png").exists());
    let red = r[0]
        .palette
        .iter()
        .find(|p| p.declared == "#ffff0000")
        .unwrap();
    assert_eq!(red.browser.as_deref(), Some("#ff0000"));
    assert_eq!(red.watch.as_deref(), Some("#ff0000"));
}

#[test]
fn a_still_the_watch_dimmed_by_itself_is_read_as_always_on() {
    // The watch dims on its own timeout, which no event records: this still
    // falls in an interactive bracket but shows the always-on look.
    let face = FaceXml::parse(XML).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cmp = Comparer::new(64, 64);
    let mut dimmed = capture("dense-0005", T, 2_600.0, (T - 90.0, T + 50.0), true);
    dimmed.ambient = false;
    let awake = capture(
        "dense-0006",
        T + 1_000.0,
        3_600.0,
        (T + 950.0, T + 1_040.0),
        false,
    );
    let r = measures::stills(
        &mut Synthetic { ink: 0 },
        &mut cmp,
        &face,
        &[dimmed, awake],
        &BTreeMap::new(),
        dir.path(),
    )
    .unwrap()
    .stills;
    assert!(
        r[0].ambient && !r[0].ambient_by_events,
        "{:?}",
        (r[0].ambient, r[0].ambient_by_events)
    );
    assert!(r[0].residual < 0.5, "residual {}", r[0].residual);
    assert!(!r[1].ambient && !r[1].ambient_by_events);
}

#[test]
fn a_known_colour_difference_is_measured() {
    let face = FaceXml::parse(XML).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cmp = Comparer::new(64, 64);
    // The watch's red is darker than the browser's.
    let watch = Synthetic { ink: 60 }
        .draw(&Frame {
            t: T,
            elapsed: 2_600.0,
            ..Frame::default()
        })
        .unwrap();
    let captures = [Capture {
        name: "interactive-01".into(),
        image: watch,
        bracket: (T - 50.0, T + 50.0),
        ambient: false,
    }];
    let r = measures::stills(
        &mut Synthetic { ink: 0 },
        &mut cmp,
        &face,
        &captures,
        &BTreeMap::new(),
        dir.path(),
    )
    .unwrap()
    .stills;
    let red = r[0]
        .palette
        .iter()
        .find(|p| p.declared == "#ffff0000")
        .unwrap();
    assert_eq!(red.watch.as_deref(), Some("#c30000"));
    assert!(red.delta_e.unwrap() > 5.0);
    assert!(r[0].m1_share > 0.0);
    let bar = r[0].elements.iter().find(|e| e.index == BAR).unwrap();
    let dot = r[0].elements.iter().find(|e| e.index == DOT).unwrap();
    assert!(
        bar.residual > dot.residual,
        "the difference is in the bar: {bar:?} {dot:?}"
    );
}

#[test]
fn the_stills_give_the_timeline_and_a_black_still_is_named() {
    let face = FaceXml::parse(XML).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cmp = Comparer::new(64, 64);
    // Five stills seven seconds apart, the timeline 600 ms ahead of the
    // first still's instant; and an always-on still that came back black.
    let mut captures: Vec<Capture> = (0..5)
        .map(|i| {
            let t = T + 7_000.0 * i as f64;
            capture(
                &format!("interactive-0{}", i + 1),
                t,
                600.0 + 7_000.0 * i as f64,
                (t - 50.0, t + 50.0),
                false,
            )
        })
        .collect();
    captures.push(Capture {
        name: "ambient-01".into(),
        image: Image::new(64, 64),
        bracket: (T + 40_000.0, T + 40_100.0),
        ambient: true,
    });
    let r = measures::stills(
        &mut Synthetic { ink: 0 },
        &mut cmp,
        &face,
        &captures,
        &BTreeMap::new(),
        dir.path(),
    )
    .unwrap();
    assert!(
        (r.timeline_rate - 1.0).abs() < 0.02,
        "rate {}",
        r.timeline_rate
    );
    let phase = (r.animations[0].phase_ms - 600.0).rem_euclid(4000.0);
    assert!(
        phase.min(4000.0 - phase) < 250.0,
        "phase {}",
        r.animations[0].phase_ms
    );
    assert!(r.stills.last().unwrap().black);
    assert!(!r.stills[0].black);
}

#[test]
fn dense_stills_give_the_move_into_always_on() {
    let face = FaceXml::parse(XML).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cmp = Comparer::new(64, 64);
    // Dense stills every 250 ms; the watch moves into always-on at T + 2 s.
    let at = T + 2_000.0;
    let captures: Vec<Capture> = (0..16)
        .map(|k| {
            let t = T + 250.0 * k as f64;
            capture(
                &format!("dense-{:04}", k + 1),
                t,
                250.0 * k as f64,
                (t - 40.0, t + 40.0),
                t >= at,
            )
        })
        .collect();
    let mut events = BTreeMap::new();
    events.insert("dense-sleep-before".to_string(), at - 1.0);
    events.insert("dense-sleep-after".to_string(), at);
    let r = measures::stills(
        &mut Synthetic { ink: 0 },
        &mut cmp,
        &face,
        &captures,
        &events,
        dir.path(),
    )
    .unwrap();
    let into = r.into_always_on.expect("the move into always-on");
    assert!(into.duration_ms <= 250.0, "{into:?}");
    assert!(into.from_ms <= 300.0, "{into:?}");
}

#[test]
fn a_move_made_before_the_key_is_not_reported() {
    // The watch dims on its own at T + 1 s, a second before the sleep key:
    // no still after the key catches the move, so none is reported.
    let face = FaceXml::parse(XML).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut cmp = Comparer::new(64, 64);
    let at = T + 2_000.0;
    let captures: Vec<Capture> = (0..16)
        .map(|k| {
            let t = T + 250.0 * k as f64;
            let mut c = capture(
                &format!("dense-{:04}", k + 1),
                t,
                250.0 * k as f64,
                (t - 40.0, t + 40.0),
                t >= T + 1_000.0,
            );
            c.ambient = t >= at;
            c
        })
        .collect();
    let mut events = BTreeMap::new();
    events.insert("dense-sleep-before".to_string(), at - 1.0);
    events.insert("dense-sleep-after".to_string(), at);
    let r = measures::stills(
        &mut Synthetic { ink: 0 },
        &mut cmp,
        &face,
        &captures,
        &events,
        dir.path(),
    )
    .unwrap();
    assert!(r.into_always_on.is_none(), "{:?}", r.into_always_on);
}

#[test]
fn the_recording_gives_latency_timeline_and_transitions() {
    let face = FaceXml::parse(XML).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let frames_dir = dir.path().join("frames");
    let out = dir.path().join("out");
    std::fs::create_dir_all(&frames_dir).unwrap();
    std::fs::create_dir_all(&out).unwrap();
    // 40 s at 2 frames a second; the first frame is 1.3 s after the launch
    // stamp; the timeline starts at 900 ms; always-on from 20 s to 26 s.
    let launch = T;
    let fps = 2.0;
    let (latency, e_start) = (1_300.0, 900.0);
    let (sleep, wake) = (launch + latency + 20_000.0, launch + latency + 26_000.0);
    let mut frames = Vec::new();
    for k in 0..80 {
        let pts = k as f64 * 500.0;
        let t = launch + latency + pts;
        let ambient = t >= sleep && t < wake;
        let img = Synthetic { ink: 0 }
            .draw(&Frame {
                t,
                elapsed: e_start + pts,
                ambient,
                ..Frame::default()
            })
            .unwrap();
        let path = frames_dir.join(format!("frame-{:05}.png", k + 1));
        img.write(&path).unwrap();
        frames.push(path);
    }
    let mut events = BTreeMap::new();
    events.insert("record-launch".to_string(), launch);
    events.insert("sleep-before".to_string(), sleep - 1.0);
    events.insert("ambient".to_string(), sleep);
    events.insert("wakeup-before".to_string(), wake - 1.0);
    let mut cmp = Comparer::new(64, 64);
    let r = measures::recording(
        &mut Synthetic { ink: 0 },
        &mut cmp,
        &face,
        &frames,
        fps,
        &events,
        &out,
    )
    .unwrap();
    assert!(
        (r.start_latency_ms - latency).abs() < 60.0,
        "latency {}",
        r.start_latency_ms
    );
    assert!(
        (r.timeline_rate - 1.0).abs() < 0.02,
        "rate {}",
        r.timeline_rate
    );
    assert!((r.animations[0].fitted_period_ms - 4000.0).abs() < 100.0);
    let phase = (r.animations[0].phase_ms - e_start).rem_euclid(4000.0);
    assert!(
        phase.min(4000.0 - phase) < 250.0,
        "phase {}",
        r.animations[0].phase_ms
    );
    let into = r.into_always_on.as_ref().expect("the move into always-on");
    assert!(into.duration_ms <= 1000.0, "{into:?}");
    assert!(r.out_of_always_on.is_some());
    assert_eq!(r.residuals.len(), 80);
    assert!(out.join("browser-00080.png").exists());
}

#[test]
fn a_recording_frame_of_another_size_is_refused() {
    let face = FaceXml::parse(XML).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let frame = dir.path().join("frame-00001.png");
    Image::new(32, 32).write(&frame).unwrap();
    let mut events = BTreeMap::new();
    events.insert("record-launch".to_string(), T);
    let e = measures::recording(
        &mut Synthetic { ink: 0 },
        &mut Comparer::new(64, 64),
        &face,
        &[frame],
        5.0,
        &events,
        dir.path(),
    )
    .unwrap_err();
    assert!(e.contains("32x32"), "{e}");
}
