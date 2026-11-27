//! A resource's configuration (ResTable_config), read into the fields the
//! unpacker uses and written as Android's qualifier string, such as
//! `round-xhdpi-v30`. The qualifier names each configuration's directory in
//! the tree, so two configurations of one resource never collide.

use crate::bytes::{Result, slice, u8_at, u16_at};

#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Config {
    pub mcc: u16,
    pub mnc: u16,
    pub language: String,
    pub region: String,
    pub script: String,
    pub orientation: u8,
    pub touchscreen: u8,
    pub density: u16,
    pub keyboard: u8,
    pub navigation: u8,
    pub input_flags: u8,
    pub screen_width: u16,
    pub screen_height: u16,
    pub sdk: u16,
    pub screen_layout: u8,
    pub ui_mode: u8,
    pub smallest_width_dp: u16,
    pub width_dp: u16,
    pub height_dp: u16,
    pub screen_layout2: u8,
    pub color_mode: u8,
    /// Bytes past the fields above that are not zero, kept so that an unknown
    /// configuration still gets a name of its own.
    pub unknown: Vec<u8>,
}

/// A language or region code. A packed three-character code counts from
/// `base`: `a` for a language, `0` for a region, as Android packs them.
fn locale_part(data: &[u8], at: usize, base: u8) -> Result<String> {
    let b = slice(data, at, 2)?;
    if b[0] == 0 {
        return Ok(String::new());
    }
    if b[0] & 0x80 != 0 {
        // A packed three-character code: three five-bit values, as Android's
        // packLanguageOrRegion writes them.
        let first = b[1] & 0x1f;
        let second = ((b[1] & 0xe0) >> 5) | ((b[0] & 0x03) << 3);
        let third = (b[0] & 0x7c) >> 2;
        return Ok([first, second, third]
            .iter()
            .map(|&n| (base + n) as char)
            .collect());
    }
    Ok(String::from_utf8_lossy(b).into_owned())
}

impl Config {
    pub fn parse(data: &[u8], at: usize) -> Result<Config> {
        let size = crate::bytes::u32_at(data, at)? as usize;
        let field8 = |o: usize| if o < size { u8_at(data, at + o) } else { Ok(0) };
        let field16 = |o: usize| {
            if o + 1 < size {
                u16_at(data, at + o)
            } else {
                Ok(0)
            }
        };
        let script = if size >= 40 {
            let s = slice(data, at + 36, 4)?;
            String::from_utf8_lossy(s)
                .trim_end_matches('\0')
                .to_string()
        } else {
            String::new()
        };
        // The locale variant (bytes 40 to 48) and anything past byte 52 are
        // not named field by field.
        let mut unknown = Vec::new();
        if size >= 48 {
            let variant = slice(data, at + 40, 8)?;
            if variant.iter().any(|&b| b != 0) {
                unknown.extend_from_slice(variant);
            }
        }
        if size > 52 {
            let rest = slice(data, at + 52, size - 52)?;
            if rest.iter().any(|&b| b != 0) {
                unknown.extend_from_slice(rest);
            }
        }
        Ok(Config {
            mcc: field16(4)?,
            mnc: field16(6)?,
            language: if size >= 10 {
                locale_part(data, at + 8, b'a')?
            } else {
                String::new()
            },
            region: if size >= 12 {
                locale_part(data, at + 10, b'0')?
            } else {
                String::new()
            },
            script,
            orientation: field8(12)?,
            touchscreen: field8(13)?,
            density: field16(14)?,
            keyboard: field8(16)?,
            navigation: field8(17)?,
            input_flags: field8(18)?,
            screen_width: field16(20)?,
            screen_height: field16(22)?,
            sdk: field16(24)?,
            screen_layout: field8(28)?,
            ui_mode: field8(29)?,
            smallest_width_dp: field16(30)?,
            width_dp: field16(32)?,
            height_dp: field16(34)?,
            screen_layout2: field8(48)?,
            color_mode: field8(49)?,
            unknown,
        })
    }

    pub fn is_default(&self) -> bool {
        self.qualifier().is_empty()
    }

    /// Android's qualifier string, in Android's order; empty for the default.
    pub fn qualifier(&self) -> String {
        let mut q: Vec<String> = Vec::new();
        if self.mcc != 0 {
            q.push(format!("mcc{}", self.mcc));
        }
        if self.mnc != 0 {
            q.push(format!("mnc{}", self.mnc));
        }
        if !self.language.is_empty() {
            if !self.script.is_empty() {
                let mut s = format!("b+{}+{}", self.language, self.script);
                if !self.region.is_empty() {
                    s.push('+');
                    s.push_str(&self.region);
                }
                q.push(s);
            } else if self.region.is_empty() {
                q.push(self.language.clone());
            } else {
                q.push(format!("{}-r{}", self.language, self.region));
            }
        }
        match self.screen_layout & 0xc0 {
            0x40 => q.push("ldltr".into()),
            0x80 => q.push("ldrtl".into()),
            _ => {}
        }
        if self.smallest_width_dp != 0 {
            q.push(format!("sw{}dp", self.smallest_width_dp));
        }
        if self.width_dp != 0 {
            q.push(format!("w{}dp", self.width_dp));
        }
        if self.height_dp != 0 {
            q.push(format!("h{}dp", self.height_dp));
        }
        match self.screen_layout & 0x0f {
            1 => q.push("small".into()),
            2 => q.push("normal".into()),
            3 => q.push("large".into()),
            4 => q.push("xlarge".into()),
            _ => {}
        }
        match self.screen_layout & 0x30 {
            0x10 => q.push("notlong".into()),
            0x20 => q.push("long".into()),
            _ => {}
        }
        match self.screen_layout2 & 0x03 {
            1 => q.push("notround".into()),
            2 => q.push("round".into()),
            _ => {}
        }
        match self.color_mode & 0x03 {
            1 => q.push("nowidecg".into()),
            2 => q.push("widecg".into()),
            _ => {}
        }
        match self.color_mode & 0x0c {
            0x04 => q.push("lowdr".into()),
            0x08 => q.push("highdr".into()),
            _ => {}
        }
        match self.orientation {
            1 => q.push("port".into()),
            2 => q.push("land".into()),
            3 => q.push("square".into()),
            _ => {}
        }
        match self.ui_mode & 0x0f {
            2 => q.push("desk".into()),
            3 => q.push("car".into()),
            4 => q.push("television".into()),
            5 => q.push("appliance".into()),
            6 => q.push("watch".into()),
            7 => q.push("vrheadset".into()),
            _ => {}
        }
        match self.ui_mode & 0x30 {
            0x10 => q.push("notnight".into()),
            0x20 => q.push("night".into()),
            _ => {}
        }
        match self.density {
            0 => {}
            120 => q.push("ldpi".into()),
            160 => q.push("mdpi".into()),
            213 => q.push("tvdpi".into()),
            240 => q.push("hdpi".into()),
            320 => q.push("xhdpi".into()),
            480 => q.push("xxhdpi".into()),
            640 => q.push("xxxhdpi".into()),
            0xfffe => q.push("anydpi".into()),
            0xffff => q.push("nodpi".into()),
            d => q.push(format!("{d}dpi")),
        }
        match self.touchscreen {
            1 => q.push("notouch".into()),
            3 => q.push("finger".into()),
            _ => {}
        }
        match self.input_flags & 0x03 {
            1 => q.push("keysexposed".into()),
            2 => q.push("keyshidden".into()),
            3 => q.push("keyssoft".into()),
            _ => {}
        }
        match self.keyboard {
            1 => q.push("nokeys".into()),
            2 => q.push("qwerty".into()),
            3 => q.push("12key".into()),
            _ => {}
        }
        match self.input_flags & 0x0c {
            0x04 => q.push("navexposed".into()),
            0x08 => q.push("navhidden".into()),
            _ => {}
        }
        match self.navigation {
            1 => q.push("nonav".into()),
            2 => q.push("dpad".into()),
            3 => q.push("trackball".into()),
            4 => q.push("wheel".into()),
            _ => {}
        }
        if self.screen_width != 0 || self.screen_height != 0 {
            q.push(format!("{}x{}", self.screen_width, self.screen_height));
        }
        if self.sdk != 0 {
            q.push(format!("v{}", self.sdk));
        }
        if !self.unknown.is_empty() {
            let hex: String = self.unknown.iter().map(|b| format!("{b:02x}")).collect();
            q.push(format!("x{hex}"));
        }
        q.join("-")
    }

    /// The directory a resource of this type and configuration lives in.
    pub fn dir(&self, kind: &str) -> String {
        let q = self.qualifier();
        if q.is_empty() {
            kind.to_string()
        } else {
            format!("{kind}-{q}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn a_packed_region_is_read_in_digits() {
        // es-r419: Android packs a three-character region from '0', and a
        // language from 'a'.
        assert_eq!(super::locale_part(&[0xa4, 0x24], 0, b'0').unwrap(), "419");
        assert_eq!(super::locale_part(&[0xad, 0x05], 0, b'a').unwrap(), "fil");
    }

    #[test]
    fn the_default_has_no_qualifier() {
        assert_eq!(Config::default().qualifier(), "");
        assert_eq!(Config::default().dir("drawable"), "drawable");
    }

    #[test]
    fn qualifiers_come_in_androids_order() {
        let c = Config {
            language: "en".into(),
            region: "US".into(),
            screen_layout2: 2,
            ui_mode: 0x26,
            density: 320,
            sdk: 30,
            ..Config::default()
        };
        assert_eq!(c.qualifier(), "en-rUS-round-watch-night-xhdpi-v30");
        assert_eq!(
            c.dir("drawable"),
            "drawable-en-rUS-round-watch-night-xhdpi-v30"
        );
    }

    #[test]
    fn nodpi_and_unlisted_densities_are_named() {
        let nodpi = Config {
            density: 0xffff,
            ..Config::default()
        };
        let odd = Config {
            density: 280,
            ..Config::default()
        };
        assert_eq!(nodpi.qualifier(), "nodpi");
        assert_eq!(odd.qualifier(), "280dpi");
    }
}
