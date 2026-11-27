//! What the measures take from a face's XML: its moving elements, its
//! Animations and its declared colours. Elements are numbered by their place
//! in document order, the root being 0, as the proof page numbers them.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Motion {
    /// A Transform whose value is an expression: drawn from the instant.
    Clock,
    /// An Animation, or animated images: a phase the instant cannot give.
    Loop,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Moving {
    pub index: usize,
    pub element: String,
    pub name: String,
    pub motion: Motion,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Animation {
    pub index: usize,
    /// The element the Animation moves.
    pub moves: usize,
    pub duration_ms: f64,
    pub repeat: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct FaceXml {
    pub width: u32,
    pub height: u32,
    pub moving: Vec<Moving>,
    pub animations: Vec<Animation>,
    /// Every colour the XML declares, with the element that owns it.
    pub palette: Vec<PaletteColour>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct PaletteColour {
    pub hex: String,
    /// The nearest enclosing part, group or scene: the element whose drawn
    /// area M4 reads the colour within.
    pub owner: usize,
    /// True when the owner is the scene (or the root): its colour is the
    /// background, read over the whole round screen.
    pub whole: bool,
}

/// The elements whose drawn area a colour is read within.
const OWNERS: [&str; 7] = [
    "PartDraw",
    "PartImage",
    "PartText",
    "PartAnimatedImage",
    "Group",
    "Scene",
    "ComplicationSlot",
];

const HANDS: [&str; 3] = ["HourHand", "MinuteHand", "SecondHand"];
const ANIMATED: [&str; 4] = [
    "AnimatedImages",
    "AnimatedImage",
    "SequenceImages",
    "AnimationController",
];

fn is_colour(v: &str) -> bool {
    let Some(h) = v.strip_prefix('#') else {
        return false;
    };
    (h.len() == 6 || h.len() == 8) && h.chars().all(|c| c.is_ascii_hexdigit())
}

impl FaceXml {
    pub fn parse(xml: &str) -> Result<FaceXml, String> {
        let doc = roxmltree::Document::parse(xml)
            .map_err(|e| format!("the face's XML does not parse: {e}"))?;
        let elements: Vec<roxmltree::Node> = doc
            .root_element()
            .descendants()
            .filter(|n| n.is_element())
            .collect();
        let index_of = |n: roxmltree::Node| elements.iter().position(|e| *e == n);
        let root = doc.root_element();
        let mut f = FaceXml {
            width: root
                .attribute("width")
                .and_then(|v| v.parse().ok())
                .unwrap_or(450),
            height: root
                .attribute("height")
                .and_then(|v| v.parse().ok())
                .unwrap_or(450),
            ..FaceXml::default()
        };
        let mut moving: Vec<Moving> = Vec::new();
        let add = |n: roxmltree::Node, motion: Motion, moving: &mut Vec<Moving>| {
            let Some(index) = index_of(n) else { return };
            if let Some(m) = moving.iter_mut().find(|m| m.index == index) {
                if motion == Motion::Loop {
                    m.motion = Motion::Loop;
                }
                return;
            }
            moving.push(Moving {
                index,
                element: n.tag_name().name().to_string(),
                name: n.attribute("name").unwrap_or("").to_string(),
                motion,
            });
        };
        for (i, n) in elements.iter().enumerate() {
            let tag = n.tag_name().name();
            for a in n.attributes() {
                if is_colour(a.value()) {
                    let found = n
                        .ancestors()
                        .find(|x| x.is_element() && OWNERS.contains(&x.tag_name().name()));
                    let owner = found.and_then(index_of).unwrap_or(0);
                    let whole = found.is_none_or(|x| x.has_tag_name("Scene"));
                    let c = PaletteColour {
                        hex: a.value().to_ascii_lowercase(),
                        owner,
                        whole,
                    };
                    if !f.palette.contains(&c) {
                        f.palette.push(c);
                    }
                }
            }
            match tag {
                "Transform" => {
                    let target = n.parent_element().unwrap_or(*n);
                    let animated = n.children().any(|c| c.has_tag_name("Animation"));
                    if animated {
                        add(target, Motion::Loop, &mut moving);
                    } else if n.attribute("value").is_some_and(|v| v.contains('[')) {
                        add(target, Motion::Clock, &mut moving);
                    }
                }
                "Animation" => {
                    let moves = n
                        .parent_element()
                        .and_then(|t| t.parent_element())
                        .and_then(index_of)
                        .unwrap_or(0);
                    f.animations.push(Animation {
                        index: i,
                        moves,
                        duration_ms: n
                            .attribute("duration")
                            .and_then(|v| v.parse::<f64>().ok())
                            .unwrap_or(0.0)
                            * 1000.0,
                        repeat: n
                            .attribute("repeat")
                            .and_then(|v| v.parse().ok())
                            .unwrap_or(0),
                    });
                }
                t if HANDS.contains(&t) => add(*n, Motion::Clock, &mut moving),
                t if ANIMATED.contains(&t) => add(*n, Motion::Loop, &mut moving),
                _ => {}
            }
        }
        moving.sort_by_key(|m| m.index);
        f.moving = moving;
        Ok(f)
    }

    /// The longest period among the face's repeating Animations, in ms: the
    /// span the fit searches for the animation timeline's phase. Zero when
    /// nothing loops.
    pub fn loop_span(&self) -> f64 {
        fn gcd(a: u64, b: u64) -> u64 {
            if b == 0 { a } else { gcd(b, a % b) }
        }
        let periods: Vec<u64> = self
            .periods()
            .iter()
            .map(|p| ((p / 10.0).round() as u64).max(1))
            .collect();
        if periods.is_empty() {
            return 0.0;
        }
        // The loops' common cycle, in steps of 10 ms, kept to two minutes.
        let lcm = periods
            .iter()
            .fold(1u64, |acc, &p| (acc / gcd(acc, p) * p).min(12_000));
        lcm as f64 * 10.0
    }

    fn periods(&self) -> Vec<f64> {
        self.animations
            .iter()
            .filter(|a| a.repeat != 0 && a.duration_ms > 0.0)
            .map(|a| a.duration_ms)
            .collect()
    }

    /// The coarse grid's steps across `loop_span`: 24 to the shortest loop,
    /// at most 240.
    pub fn loop_steps(&self) -> usize {
        let shortest = self.periods().into_iter().fold(f64::INFINITY, f64::min);
        if !shortest.is_finite() {
            return 1;
        }
        ((self.loop_span() / (shortest / 24.0)).ceil() as usize).clamp(24, 240)
    }
}

#[cfg(test)]
mod tests {
    use super::{FaceXml, Motion};

    const XML: &str = r##"<WatchFace width="456" height="456">
  <Scene backgroundColor="#FF000000">
    <PartDraw name="needle" x="0" y="0" width="456" height="456">
      <Transform target="angle" value="[SECOND_MILLISECOND] * 6"/>
      <Line><Stroke color="#ffE8E0D0" thickness="2"/></Line>
    </PartDraw>
    <Group name="seal">
      <Transform target="scaleX" value="1.04">
        <Animation duration="4" repeat="-1" interpolation="EASE_IN_OUT"/>
      </Transform>
    </Group>
    <AnalogClock><SecondHand resource="hand"/></AnalogClock>
  </Scene>
</WatchFace>"##;

    #[test]
    fn moving_elements_animations_and_colours_come_from_the_xml() {
        let f = FaceXml::parse(XML).unwrap();
        assert_eq!((f.width, f.height), (456, 456));
        let names: Vec<(&str, Motion)> = f
            .moving
            .iter()
            .map(|m| (m.element.as_str(), m.motion))
            .collect();
        assert_eq!(
            names,
            [
                ("PartDraw", Motion::Clock),
                ("Group", Motion::Loop),
                ("SecondHand", Motion::Clock)
            ]
        );
        assert_eq!(f.moving[0].index, 2);
        assert_eq!(f.animations.len(), 1);
        assert_eq!(f.animations[0].duration_ms, 4000.0);
        assert_eq!(f.animations[0].moves, f.moving[1].index);
        assert_eq!(f.loop_span(), 4000.0);
        let hexes: Vec<(&str, usize)> = f
            .palette
            .iter()
            .map(|p| (p.hex.as_str(), p.owner))
            .collect();
        assert_eq!(hexes, [("#ff000000", 1), ("#ffe8e0d0", 2)]);
        assert_eq!(f.loop_steps(), 24);
    }

    #[test]
    fn unequal_loops_are_searched_over_their_common_cycle() {
        let xml = r#"<WatchFace><Scene><Group><Transform target="alpha" from="0" to="1"><Animation duration="4" repeat="-1"/></Transform></Group><Group><Transform target="alpha" from="0" to="1"><Animation duration="10" repeat="-1"/></Transform></Group></Scene></WatchFace>"#;
        let f = FaceXml::parse(xml).unwrap();
        assert_eq!(f.loop_span(), 20_000.0);
        assert_eq!(f.loop_steps(), 120);
    }
}
