//! Browse native add-ons. Search, category and pasted INI text are temporary.
use super::widgets;
use crate::app::App;
use crate::i18n::{Locale, gettext};
use crate::marketplace::{Item, LyricsStyle, SCHEMES, Selection};
use crate::model::Action;
use crate::theme::{self, Icon, Palette};
use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};
use std::borrow::Cow;

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    All,
    Lyrics,
    Extensions,
    Themes,
    Active,
}

#[derive(Default, Clone)]
struct Filter {
    tab: Tab,
    query: String,
}

impl Item {
    fn tab(&self) -> Tab {
        match self {
            Self::Theme(_) => Tab::Themes,
            Self::Lyrics(_) => Tab::Lyrics,
            _ => Tab::Extensions,
        }
    }

    fn title(&self, locale: Locale) -> Cow<'static, str> {
        match self {
            Self::Theme(s) => s.name.clone(),
            Self::Lyrics(LyricsStyle::Spicy) => "Spicy Glow".into(),
            Self::Lyrics(_) => "Silk".into(),
            Self::Volume => gettext(locale, "Volume percentage"),
            Self::Remaining => gettext(locale, "Time remaining"),
            Self::MusicHome => gettext(locale, "Music only"),
        }
    }

    fn detail(&self, locale: Locale) -> Cow<'static, str> {
        match self {
            Self::Theme(s) if s.dark => gettext(locale, "Dark palette"),
            Self::Theme(_) => gettext(locale, "Light palette"),
            Self::Lyrics(LyricsStyle::Spicy) => gettext(
                locale,
                "Spicy Lyrics style with vivid highlights and a warm glow.",
            ),
            Self::Lyrics(_) => gettext(
                locale,
                "Apple Music style with soft fades and floating words.",
            ),
            Self::Volume => gettext(locale, "Show the exact level beside the volume slider."),
            Self::Remaining => gettext(locale, "Count down to the end of the track in the player."),
            Self::MusicHome => gettext(
                locale,
                "Hide podcast suggestions and podcast shortcuts on Home.",
            ),
        }
    }

    fn matches(&self, locale: Locale, tab: Tab, needle: &str, selection: &Selection) -> bool {
        let in_tab = match tab {
            Tab::All => true,
            Tab::Active => selection.active(self),
            other => self.tab() == other,
        };
        let aliases = match self {
            Self::Lyrics(LyricsStyle::Spicy) => "spicylyrics spicy lyrics karaoke",
            Self::Lyrics(_) => "apple music lyrics amll karaoke",
            Self::Theme(_) => "theme",
            Self::MusicHome => "hide podcasts",
            _ => "player",
        };
        in_tab
            && (needle.is_empty()
                || aliases.contains(needle)
                || self.title(locale).to_lowercase().contains(needle)
                || self.detail(locale).to_lowercase().contains(needle))
    }
}

fn catalog(selection: &Selection) -> impl Iterator<Item = Item> + '_ {
    [
        Item::Lyrics(LyricsStyle::Spicy),
        Item::Lyrics(LyricsStyle::Silk),
    ]
    .into_iter()
    .chain(selection.imports.iter().cloned().map(Item::Theme))
    .chain(SCHEMES.iter().take(4).cloned().map(Item::Theme))
    .chain([Item::Volume, Item::Remaining, Item::MusicHome])
    .chain(SCHEMES.iter().skip(4).cloned().map(Item::Theme))
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = app.palette;
    let locale = app.locale;
    let id = egui::Id::unique("marketplace-filter");
    let mut filter = ui.data(|d| d.get_temp::<Filter>(id)).unwrap_or_default();
    let selection = &app.settings.marketplace;
    let count = catalog(selection)
        .filter(|item| selection.active(item))
        .count();
    let title = gettext(locale, "Marketplace");
    let search = |ui: &mut Ui, query: &mut String| {
        widgets::search_field(
            ui,
            &p,
            locale,
            id.with("search"),
            query,
            &gettext(locale, "Search add-ons"),
            ui.available_width().min(260.0),
        );
    };
    ui.add_space(8.0);
    if ui.available_width() > 520.0 {
        ui.horizontal(|ui| {
            if !app.settings.sidebar_visible {
                let (rect, _) = ui.allocate_exact_size(vec2(84.0, 30.0), Sense::hover());
                widgets::tame_mark(ui, rect);
            }
            theme::text(ui, title.as_ref(), theme::bold(28.0), p.text);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                search(ui, &mut filter.query)
            });
        });
    } else {
        theme::text(ui, title.as_ref(), theme::bold(28.0), p.text);
        search(ui, &mut filter.query);
    }
    ui.add_space(6.0);
    let tabs = [
        (Tab::All, gettext(locale, "All")),
        (Tab::Lyrics, gettext(locale, "Lyrics")),
        (Tab::Themes, gettext(locale, "Themes")),
        (Tab::Extensions, gettext(locale, "Extensions")),
        (
            Tab::Active,
            format!("{}  {count}", gettext(locale, "Active")).into(),
        ),
    ];
    if let Some(tab) = widgets::wrapped_chips(
        ui,
        &p,
        &tabs.each_ref().map(|(tab, label)| (*tab, label.as_ref())),
        filter.tab,
    ) {
        filter.tab = tab;
    }
    ui.add_space(8.0);
    if filter.tab == Tab::Themes {
        egui::CollapsingHeader::new(gettext(locale, "Import Spicetify palettes").as_ref()).show(
            ui,
            |ui| {
                let input = id.with("color.ini");
                let mut source = ui.data(|d| d.get_temp::<String>(input)).unwrap_or_default();
                egui::ScrollArea::vertical()
                    .id_salt("palette-source")
                    .max_height(110.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut source)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY)
                                .char_limit(65536)
                                .hint_text(
                                    gettext(locale, "Paste the contents of color.ini").as_ref(),
                                ),
                        );
                    });
                let parsed = crate::marketplace::parse_ini(&source);
                if !source.trim().is_empty() && parsed.is_empty() {
                    theme::subtle(ui, &p, &gettext(locale, "No readable palettes found"));
                }
                egui::ScrollArea::vertical()
                    .id_salt("palette-previews")
                    .max_height(162.0)
                    .show(ui, |ui| {
                        for scheme in parsed
                            .iter()
                            .filter(|s| !selection.imports.contains(s))
                            .chain(&selection.imports)
                        {
                            let colors = scheme.palette();
                            let saved = selection.imports.contains(scheme);
                            ui.horizontal_wrapped(|ui| {
                                for color in [colors.window, colors.text, colors.accent] {
                                    let (rect, _) =
                                        ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                                    ui.painter().circle_filled(rect.center(), 7.0, color);
                                }
                                theme::text(ui, scheme.name.as_ref(), theme::medium(13.0), p.text);
                                let label = if saved {
                                    gettext(locale, "Remove")
                                } else {
                                    gettext(locale, "Save")
                                };
                                if theme::soft_button(ui, &p, None, &label, false).clicked() {
                                    app.actions.push(if saved {
                                        Action::RemovePalette(scheme.id.to_string())
                                    } else {
                                        Action::ImportPalette(scheme.clone())
                                    });
                                }
                            });
                        }
                    });
                ui.data_mut(|d| d.insert_temp(input, source));
            },
        );
    }
    let needle = filter.query.trim().to_lowercase();
    let items: Vec<_> = catalog(selection)
        .filter(|item| item.matches(locale, filter.tab, &needle, selection))
        .collect();
    if items.is_empty() {
        let message = if needle.is_empty() {
            gettext(locale, "No active add-ons")
        } else {
            gettext(locale, "No matching add-ons")
        };
        theme::section_title(ui, &p, &message);
        if theme::soft_button(ui, &p, None, &gettext(locale, "Show all"), false).clicked() {
            filter = Filter::default();
        }
    }
    let gap = 14.0;
    let columns = (((ui.available_width() + gap) / (235.0 + gap)).floor() as usize).clamp(1, 5);
    let width = ((ui.available_width() - gap * (columns - 1) as f32) / columns as f32).floor();
    ui.spacing_mut().item_spacing = vec2(gap, gap);
    for row in items.chunks(columns) {
        ui.horizontal(|ui| {
            for item in row {
                let active = selection.active(item);
                let key = match item {
                    Item::Theme(s) => s.id.clone(),
                    _ => item.title(locale),
                };
                ui.push_id(key.as_ref(), |ui| {
                    if card(ui, locale, &p, item, active, width) {
                        app.actions.push(Action::ToggleAddon(item.clone()));
                    }
                });
            }
        });
    }
    ui.data_mut(|d| d.insert_temp(id, filter));
}

fn card(ui: &mut Ui, locale: Locale, p: &Palette, item: &Item, active: bool, width: f32) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 210.0), Sense::hover());
    let title = item.title(locale);
    let detail = item.detail(locale);
    let response = ui
        .interact(rect, ui.scope_id().with("toggle"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), active, title.as_ref())
    });
    let paint = ui.painter();
    paint.rect_filled(
        rect,
        14,
        if response.hovered() {
            p.surface_hover
        } else {
            p.panel
        },
    );
    paint.rect_stroke(
        rect,
        14,
        Stroke::new(1.0, if active { p.accent } else { p.outline }),
        egui::StrokeKind::Inside,
    );
    theme::focus_ring(ui, &response);
    let inner = rect.shrink(13.0);
    let preview = Rect::from_min_size(inner.min, vec2(inner.width(), 80.0));
    thumbnail(ui, preview, item);
    let title = crate::bidi::layout(
        paint,
        &title,
        theme::bold(16.0),
        p.text,
        inner.width(),
        1,
        Some('…'),
    );
    paint.galley(inner.min + vec2(0.0, 89.0), title, p.text);
    if let Item::Theme(s) = item {
        let colors = s.palette();
        for (i, color) in [
            colors.window,
            colors.surface,
            colors.secondary,
            colors.text,
            colors.accent,
        ]
        .into_iter()
        .enumerate()
        {
            paint.circle_filled(inner.min + vec2(6.0 + 18.0 * i as f32, 124.0), 6.0, color);
        }
    } else {
        let desc = crate::bidi::layout(
            paint,
            &detail,
            theme::regular(13.0),
            p.secondary,
            inner.width(),
            2,
            Some('…'),
        );
        paint.galley(inner.min + vec2(0.0, 112.0), desc, p.secondary);
    }
    let category = match item.tab() {
        Tab::Lyrics => gettext(locale, "Lyrics"),
        Tab::Themes => detail,
        _ => gettext(locale, "Extension"),
    };
    let verb = if active {
        gettext(locale, "Disable")
    } else if matches!(item, Item::Theme(_)) {
        gettext(locale, "Apply")
    } else {
        gettext(locale, "Enable")
    };
    let button = crate::bidi::layout_line(
        paint,
        verb,
        theme::semibold(13.0),
        if active { p.on_accent } else { p.text },
    );
    let size = vec2(button.size().x + 28.0, 28.0);
    let pill = Rect::from_min_size(inner.max - size, size);
    paint.rect_filled(pill, 14, if active { p.accent } else { p.surface_active });
    paint.galley(pill.center() - button.size() * 0.5, button, p.text);
    let label = crate::bidi::layout(
        paint,
        &category,
        theme::medium(12.0),
        p.secondary,
        (pill.left() - inner.left() - 4.0).max(1.0),
        1,
        Some('…'),
    );
    paint.galley(
        pos2(inner.left(), pill.center().y - label.size().y * 0.5),
        label,
        p.secondary,
    );
    response.on_hover_text(item.detail(locale)).clicked()
}

// Each swatch is drawn from the same palette as the app, including its
// foreground and play button. No thumbnails need downloading or caching.
fn thumbnail(ui: &Ui, rect: Rect, item: &Item) {
    let paint = ui.painter().with_clip_rect(rect);
    let center = rect.center();
    match item {
        Item::Theme(s) => {
            let p = s.palette();
            paint.rect_filled(rect, 8, p.window);
            let left = rect.left() + rect.width() * 0.28;
            paint.rect_filled(
                Rect::from_min_max(rect.min, pos2(left, rect.bottom())),
                egui::CornerRadius {
                    nw: 8,
                    sw: 8,
                    ..Default::default()
                },
                p.panel,
            );
            for i in 0..4 {
                let start = rect.min + vec2(10.0, 15.0 + i as f32 * 14.0);
                let c = if i == 1 { p.accent } else { p.secondary };
                paint.circle_filled(start, 2.0, c);
                paint.rect_filled(
                    Rect::from_min_size(
                        start + vec2(6.0, -1.5),
                        vec2((left - rect.left() - 26.0).max(5.0), 3.0),
                    ),
                    2,
                    c,
                );
            }
            let art = Rect::from_min_size(pos2(left + 10.0, rect.top() + 12.0), vec2(35.0, 35.0));
            paint.rect_filled(art, 5, p.surface_active);
            paint.circle_filled(art.center(), 11.0, p.accent);
            paint.circle_filled(art.center(), 3.5, p.panel);
            let w = (rect.right() - art.right() - 18.0).max(1.0);
            for (y, len, h, c) in [(7.0, 0.76, 6.0, p.text), (19.0, 0.5, 4.0, p.secondary)] {
                paint.rect_filled(
                    Rect::from_min_size(art.right_top() + vec2(8.0, y), vec2(w * len, h)),
                    2,
                    c,
                );
            }
            let start = art.left_bottom() + vec2(0.0, 15.0);
            let end = pos2(rect.right() - 12.0, start.y);
            paint.line_segment([start, end], Stroke::new(3.0, p.outline));
            paint.line_segment([start, start.lerp(end, 0.58)], Stroke::new(3.0, p.accent));
        }
        Item::Lyrics(style) => {
            let spicy = *style == LyricsStyle::Spicy;
            let (base, glow, text) = if spicy {
                (
                    Color32::from_rgb(67, 15, 43),
                    Color32::from_rgb(223, 67, 49),
                    Color32::from_rgb(255, 218, 156),
                )
            } else {
                (
                    Color32::from_rgb(34, 30, 75),
                    Color32::from_rgb(135, 106, 203),
                    Color32::WHITE,
                )
            };
            paint.rect_filled(rect, 8, base);
            let mut mesh = egui::Mesh::default();
            // Inset the gradient so it fades before the rounded corners.
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                for y in [0.0, 1.0] {
                    let intensity = (std::f32::consts::PI * t).sin() * (0.92 - y * 0.36) * t.sqrt();
                    mesh.colored_vertex(
                        rect.shrink2(vec2(8.0, 0.0)).lerp_inside(vec2(t, y)),
                        glow.gamma_multiply(intensity.max(0.0)),
                    );
                }
                if i > 0 {
                    let n = i * 2;
                    mesh.add_triangle(n - 2, n - 1, n);
                    mesh.add_triangle(n - 1, n, n + 1);
                }
            }
            paint.add(mesh);
            let x = rect.left() + 16.0;
            for (dy, txt) in [(-25.0, "In the distance"), (25.0, "Across the sky")] {
                paint.text(
                    pos2(x, center.y + dy),
                    Align2::LEFT_CENTER,
                    txt,
                    theme::bold(13.0),
                    Color32::from_white_alpha(120),
                );
            }
            paint.text(
                pos2(x, center.y),
                Align2::LEFT_CENTER,
                if spicy { "Golden hour" } else { "Soft horizon" },
                theme::bold(21.0),
                text,
            );
        }
        _ => {
            let (icon, color, label) = match item {
                Item::Volume => (Icon::Volume2, Color32::from_rgb(114, 211, 249), "74%"),
                Item::Remaining => (Icon::Clock, Color32::from_rgb(255, 189, 102), "−2:18"),
                _ => (Icon::Music, Color32::from_rgb(105, 233, 175), ""),
            };
            paint.rect_filled(rect, 8, Color32::from_gray(23));
            paint.rect_filled(rect, 8, color.gamma_multiply(0.12));
            theme::paint_icon(
                ui,
                icon,
                rect.translate(vec2(if label.is_empty() { 0.0 } else { -34.0 }, -6.0)),
                24.0,
                color,
            );
            paint.text(
                center + vec2(13.0, -6.0),
                Align2::CENTER_CENTER,
                label,
                theme::bold(22.0),
                color,
            );
            for i in 0..25 {
                let h = if label.is_empty() {
                    4.0 + ((i as f32 * 1.7).sin() * 10.0).abs()
                } else {
                    4.0
                };
                paint.rect_filled(
                    Rect::from_center_size(
                        center + vec2((i - 12) as f32 * 5.0, 18.0),
                        vec2(3.0, h),
                    ),
                    2,
                    if i < 18 || label.is_empty() {
                        color
                    } else {
                        color.gamma_multiply(0.22)
                    },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_aliases_find_the_native_styles() {
        let selection = Selection::default();
        for (name, style) in [
            ("spicylyrics", LyricsStyle::Spicy),
            ("apple music", LyricsStyle::Silk),
            ("amll", LyricsStyle::Silk),
        ] {
            let found: Vec<_> = catalog(&selection)
                .filter(|entry| entry.matches(Locale::English, Tab::Lyrics, name, &selection))
                .collect();
            assert_eq!(found, [Item::Lyrics(style)]);
        }
    }
}
