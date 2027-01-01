//! The design system's text stands out from its ground, in both themes.

use std::collections::BTreeMap;

const TOKENS: &str = include_str!("../../../design/tokens.css");

/// The ink-on-ground pairs the components set text in, and whether the light
/// theme uses the pair too.
const PAIRS: [(&str, &str, bool); 8] = [
    ("ink", "ground", true),
    ("ink-quiet", "ground", true),
    ("accent", "ground", true),
    ("ink", "raised", true),
    ("accent", "raised", true),
    ("ink-quiet", "raised", true),
    ("ground", "ink", true),
    ("ink-quiet", "dial", false),
];

/// WCAG 2.x's least contrast for text.
const LEAST: f64 = 4.5;

/// The colors a block of the tokens sets, each as its relative luminance.
fn colors(block: &str) -> BTreeMap<&str, f64> {
    let declared = block.split(';').filter_map(|line| {
        let (name, hex) = line.trim().strip_prefix("--color-")?.split_once(": #")?;
        assert_eq!(hex.len(), 6, "{name} is not an opaque color");
        let channel = |at| {
            let c = f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap()) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        Some((
            name,
            0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4),
        ))
    });
    declared.collect()
}

#[test]
fn every_ink_stands_out_from_its_ground() {
    let blocks: Vec<_> = TOKENS
        .split('{')
        .map(colors)
        .filter(|c| !c.is_empty())
        .collect();
    let [light, dark, by_class] = &blocks[..] else {
        panic!("{} blocks of colors, not three", blocks.len());
    };
    assert_eq!(dark, by_class, "the dark theme stands twice, and differs");
    let mut whole = light.clone();
    whole.extend(dark);
    for (ink, ground, in_light) in PAIRS {
        for (theme, colors) in [("light", light), ("dark", &whole)] {
            let (a, b) = (colors[ink], colors[ground]);
            let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(
                contrast >= LEAST || (theme == "light" && !in_light),
                "{ink} on {ground} in the {theme} theme: {contrast:.2}, under {LEAST}"
            );
        }
    }
}
