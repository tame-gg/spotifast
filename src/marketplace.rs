//! Native add-ons bundled with the application. No remote code or stylesheet
//! is loaded. The selected palette sits above the user's normal theme so
//! disabling it restores even a custom file or a light/dark pair.
use crate::theme::Palette;
use egui::Color32;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LyricsStyle {
    Spicy,
    Silk,
    #[default]
    #[serde(other)]
    Classic,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Selection {
    pub lyrics: LyricsStyle,
    pub volume: bool,
    pub remaining: bool,
    pub music_home: bool,
    theme: Option<String>,
    pub imports: Vec<Scheme>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Lyrics(LyricsStyle),
    Volume,
    Remaining,
    MusicHome,
    Theme(Scheme),
}

impl Selection {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn scheme(&self) -> Option<&Scheme> {
        let id = self.theme.as_deref()?;
        SCHEMES.iter().chain(&self.imports).find(|s| s.id == id)
    }

    pub fn active(&self, item: &Item) -> bool {
        match item {
            Item::Lyrics(style) => self.lyrics == *style,
            Item::Volume => self.volume,
            Item::Remaining => self.remaining,
            Item::MusicHome => self.music_home,
            Item::Theme(s) => self.theme.as_deref() == Some(s.id.as_ref()),
        }
    }

    pub fn remove(&mut self, id: &str) {
        if self.theme.as_deref() == Some(id) {
            self.clear_theme();
        }
        self.imports.retain(|s| s.id != id);
    }

    pub fn clear_theme(&mut self) {
        self.theme = None;
    }

    pub fn toggle(&mut self, item: Item) {
        let enable = !self.active(&item);
        match item {
            Item::Lyrics(style) => self.lyrics = if enable { style } else { LyricsStyle::Classic },
            Item::Volume => self.volume = enable,
            Item::Remaining => self.remaining = enable,
            Item::MusicHome => self.music_home = enable,
            Item::Theme(s) => self.theme = enable.then(|| s.id.into_owned()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scheme {
    pub id: Cow<'static, str>,
    pub name: Cow<'static, str>,
    pub dark: bool,
    // Window, panel, raised surface, text and accent, in sRGB.
    colors: [u32; 5],
}

const fn scheme(id: &'static str, name: &'static str, dark: bool, colors: [u32; 5]) -> Scheme {
    Scheme {
        id: Cow::Borrowed(id),
        name: Cow::Borrowed(name),
        dark,
        colors,
    }
}

// Native palettes inspired by the named themes, independent of their CSS.
pub static SCHEMES: &[Scheme] = &[
    scheme(
        "mocha",
        "Catppuccin Mocha",
        true,
        [0x1e1e2e, 0x181825, 0x313244, 0xcdd6f4, 0xcba6f7],
    ),
    scheme(
        "comfy",
        "Comfy",
        true,
        [0x121722, 0x192131, 0x232f44, 0xe5eeff, 0x70b7ff],
    ),
    scheme(
        "bloom",
        "Bloom",
        false,
        [0xf0f4fc, 0xe3ebfc, 0xffffff, 0x18263d, 0x215abb],
    ),
    scheme(
        "nord",
        "Nord",
        true,
        [0x2e3440, 0x272d38, 0x3b4252, 0xeceff4, 0x88c0d0],
    ),
    scheme(
        "hazy",
        "Hazy",
        true,
        [0x191520, 0x211b2c, 0x342641, 0xfff1fd, 0xf6a7ce],
    ),
    scheme(
        "lucid",
        "Lucid",
        true,
        [0x0c2022, 0x0b181e, 0x183135, 0xe3fffa, 0x67e8cf],
    ),
    scheme(
        "latte",
        "Catppuccin Latte",
        false,
        [0xeff1f5, 0xe6e9ef, 0xfafaff, 0x4c4f69, 0x8839ef],
    ),
    scheme(
        "dribbblish",
        "Dribbblish",
        true,
        [0x151517, 0x1c1b20, 0x2c292e, 0xfffaff, 0xff789e],
    ),
    scheme(
        "fluent",
        "Fluent",
        false,
        [0xf5f5f5, 0xeaeaea, 0xffffff, 0x202020, 0x0067c0],
    ),
    scheme(
        "text",
        "Text",
        true,
        [0x050606, 0x0c0d0d, 0x171918, 0xedfff0, 0x61f695],
    ),
];

impl Scheme {
    pub fn palette(&self) -> Palette {
        let [window, panel, surface, text, accent] = self.colors.map(|rgb| {
            let [_, r, g, b] = rgb.to_be_bytes();
            Color32::from_rgb(r, g, b)
        });
        let mix = |a: Color32, b: Color32, t: f32| {
            let [r, g, b, _] =
                std::array::from_fn(|i| egui::lerp(a[i] as f32..=b[i] as f32, t).round() as u8);
            Color32::from_rgb(r, g, b)
        };
        Palette {
            window,
            panel,
            surface,
            text,
            accent,
            surface_hover: mix(surface, text, 0.09),
            surface_active: mix(surface, accent, 0.20),
            outline: mix(panel, text, 0.16),
            secondary: mix(panel, text, 0.79),
            dim: mix(panel, text, 0.60),
            on_accent: if brightness(accent) > 0.18 {
                Color32::from_gray(12)
            } else {
                Color32::WHITE
            },
            accent_hover: mix(
                accent,
                if self.dark {
                    Color32::WHITE
                } else {
                    Color32::BLACK
                },
                0.15,
            ),
            overlay: surface,
            ..if self.dark {
                Palette::dark()
            } else {
                Palette::light()
            }
        }
    }
}

fn brightness(c: Color32) -> f32 {
    let c = egui::Rgba::from(c);
    c.r() * 0.2126 + c.g() * 0.7152 + c.b() * 0.0722
}

/// Spicetify color.ini has one section per scheme. Only literal colours
/// are imported. Ignore paths, environment references, CSS and scripts.
pub fn parse_ini(text: &str) -> Vec<Scheme> {
    let mut schemes = Vec::new();
    let mut section = None;
    let mut colors = std::collections::HashMap::new();
    for line in text.trim_start_matches('\u{feff}').lines().chain(["[]"]) {
        let line = line.split(';').next().unwrap_or_default().trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            if let Some(name) = section
                && let Some(s) = imported(name, &colors)
                && !schemes.contains(&s)
            {
                schemes.push(s);
            }
            section = Some(name.trim());
            colors.clear();
        } else if let Some((key, value)) = line.split_once('=') {
            let value = value.trim().trim_start_matches('#');
            if value.len() == 6
                && value.bytes().all(|b| b.is_ascii_hexdigit())
                && let Ok(rgb) = u32::from_str_radix(value, 16)
            {
                colors.insert(key.trim().to_ascii_lowercase(), rgb);
            }
        }
    }
    schemes
}

fn imported(name: &str, colors: &std::collections::HashMap<String, u32>) -> Option<Scheme> {
    if name.is_empty() || name.len() > 100 || name.chars().any(char::is_control) {
        return None;
    }
    let main = *colors.get("main")?;
    let text = *colors.get("text")?;
    let panel = colors.get("sidebar").copied().unwrap_or(main);
    let surface = colors
        .get("card")
        .or_else(|| colors.get("player"))
        .copied()
        .unwrap_or(main);
    let accent = *colors.get("accent").or_else(|| colors.get("button"))?;
    let rgb = |v: u32| {
        let [_, r, g, b] = v.to_be_bytes();
        Color32::from_rgb(r, g, b)
    };
    let contrast = |a, b| {
        let (a, b) = (brightness(rgb(a)) + 0.05, brightness(rgb(b)) + 0.05);
        a.max(b) / a.min(b)
    };
    if contrast(main, text) < 3.0 {
        return None;
    }
    let colors = [
        main,
        if contrast(panel, text) >= 3.0 {
            panel
        } else {
            main
        },
        if contrast(surface, text) >= 3.0 {
            surface
        } else {
            main
        },
        text,
        if contrast(main, accent) >= 2.0 {
            accent
        } else {
            text
        },
    ];
    Some(Scheme {
        id: format!("ini:{name}:{colors:x?}").into(),
        name: name.to_owned().into(),
        dark: brightness(rgb(main)) < brightness(rgb(text)),
        colors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn ini_import_uses_only_complete_readable_schemes() {
        let ini = "[Night]\nmain=101010\nTEXT=#eeeeff ; comment\nbutton=aaffff\n[Missing]\nmain=abcdef\n[No contrast]\nmain=000000\ntext=111111\naccent=ccffff\n[Day]\nmain=fefefe\ntext=232323\naccent=0000aa\nsidebar=000000\n[Bad]\nmain=\u{24}HOME\ntext=123456\nbutton=ffffff";
        let imports = parse_ini(ini);
        assert_eq!(imports.len(), 2);
        assert!(imports[0].dark && !imports[1].dark);
        assert_eq!(imports[1].palette().window, imports[1].palette().panel);
        let mut state = Selection {
            imports,
            ..Default::default()
        };
        state.toggle(Item::Theme(state.imports[0].clone()));
        let mut state: Selection =
            serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
        assert_eq!(state.scheme().unwrap().name, "Night");
        state.remove(&state.imports[0].id.clone());
        assert_eq!(state.imports.len(), 1);
        assert!(state.scheme().is_none());
    }

    #[test]
    fn selection_round_trips_and_restores_the_previous_theme() {
        let mut settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(settings.marketplace.is_empty());
        assert!(
            !serde_json::to_string(&settings)
                .unwrap()
                .contains("marketplace")
        );
        let previous = settings.fixed_palette();
        for scheme in SCHEMES {
            settings.marketplace.toggle(Item::Theme(scheme.clone()));
            assert_eq!(settings.fixed_palette(), Some(scheme.palette()));
            assert_eq!(settings.marketplace.scheme(), Some(scheme));
        }
        settings
            .marketplace
            .toggle(Item::Lyrics(LyricsStyle::Spicy));
        settings.marketplace.toggle(Item::Lyrics(LyricsStyle::Silk));
        settings.marketplace.toggle(Item::Volume);
        let mut restored: Settings =
            serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert_eq!(restored.marketplace, settings.marketplace);
        restored
            .marketplace
            .toggle(Item::Theme(SCHEMES.last().unwrap().clone()));
        assert_eq!(restored.fixed_palette(), previous);
        assert_eq!(restored.marketplace.lyrics, LyricsStyle::Silk);
        restored.marketplace.toggle(Item::Lyrics(LyricsStyle::Silk));
        assert_eq!(restored.marketplace.lyrics, LyricsStyle::Classic);
        assert!(restored.marketplace.volume);
    }

    #[test]
    fn future_entries_do_not_break_other_settings() {
        let s: Settings = serde_json::from_str(
            r#"{"volume":37,"marketplace":{"lyrics":"unknown","theme":"gone","music_home":true}}"#,
        )
        .unwrap();
        assert!(s.marketplace.music_home);
        assert_eq!(s.volume, 37);
        assert_eq!(s.marketplace.lyrics, LyricsStyle::Classic);
        assert!(s.marketplace.scheme().is_none());
    }
}
