//! Select: a button that lists its options under it to choose one.

use std::fmt::Display;

use super::menu::MenuRow;
use super::{Element, Response, Size, Ui, Widget};
use crate::input::{Key, KeySet};
use crate::layout::Place;
use crate::style::{Sizing, Style};

/// Size of the arrow at the end of the field.
pub(super) const CHEVRON: (f32, f32) = (10.0, 6.0);

/// A select, declared with [`Ui::select`].
///
/// # Examples
///
/// ```
/// # let mut size = 2;
/// # cpui::doctest::show(move |ui| {
/// let sizes = [(1, "Small"), (2, "Medium"), (3, "Large")];
/// ui.select(&mut size, &sizes).w(160);
/// # });
/// ```
#[derive(Debug)]
pub struct Select<'v, V, T> {
    value: &'v mut V,
    options: &'v [(V, T)],
    width: Option<Sizing>,
    size: Size,
}

impl<'a> Ui<'a> {
    /// A select showing the option whose value equals `value`.
    ///
    /// Options are value and text pairs; clicking lists them to choose from. While focused, up and
    /// down change the choice. The default width fits the longest option.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::Appearance;
    /// # let mut appearance = Appearance::System;
    /// # cpui::doctest::show(move |ui| {
    /// let options = [
    ///     (Appearance::System, "System"),
    ///     (Appearance::Light, "Light"),
    ///     (Appearance::Dark, "Dark"),
    /// ];
    /// if ui.select(&mut appearance, &options).changed() {
    ///     ui.set_appearance(appearance);
    /// }
    /// # });
    /// ```
    pub fn select<'u, V: PartialEq + Clone, T: Display>(
        &'u mut self,
        value: &'u mut V,
        options: &'u [(V, T)],
    ) -> Element<'u, 'a, Select<'u, V, T>> {
        let select = Select {
            value,
            options,
            width: None,
            size: Size::Medium,
        };
        Element::new(self, select)
    }
}

impl<V: PartialEq + Clone, T: Display> Element<'_, '_, Select<'_, V, T>> {
    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut unit = "cm";
    /// # cpui::doctest::show(move |ui| {
    /// ui.select(&mut unit, &[("cm", "Centimeters"), ("in", "Inches")]).w(200);
    /// # });
    /// ```
    pub fn w(self, width: impl Into<Sizing>) -> Self {
        let width = width.into();
        self.with(|s| s.width = Some(width))
    }

    /// The theme's small control height and note font size.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut unit = "cm";
    /// # cpui::doctest::show(move |ui| {
    /// ui.select(&mut unit, &[("cm", "cm"), ("in", "in")]).small();
    /// # });
    /// ```
    pub fn small(self) -> Self {
        self.with(|s| s.size = Size::Small)
    }

    /// The theme's large control height.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut unit = "cm";
    /// # cpui::doctest::show(move |ui| {
    /// ui.select(&mut unit, &[("cm", "Centimeters"), ("in", "Inches")]).large();
    /// # });
    /// ```
    pub fn large(self) -> Self {
        self.with(|s| s.size = Size::Large)
    }

    /// Takes the remaining width.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut unit = "cm";
    /// # cpui::doctest::show(move |ui| {
    /// ui.column().w(240).children(|ui| {
    ///     ui.select(&mut unit, &[("cm", "Centimeters"), ("in", "Inches")]).w_fill();
    /// });
    /// # });
    /// ```
    pub fn w_fill(self) -> Self {
        self.w(Sizing::FILL)
    }
}

impl<V: PartialEq + Clone, T: Display> Widget for Select<'_, V, T> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let Select {
            value,
            options,
            width,
            size,
        } = self;
        let arrows = KeySet::of(&[Key::Up, Key::Down]);
        let mut button = ui.popup_button(KeySet::ACTIVATE.union(arrows));
        let t = ui.ctx.theme;
        let mut current = options.iter().position(|(v, _)| v == value);
        // Closed, the arrows step through the options.
        if button.focused && !button.open && !options.is_empty() {
            let changed;
            (current, changed) = ui.arrow_choice((Key::Up, Key::Down), current, options.len());
            button.response.changed |= changed;
            if let Some(i) = current
                && changed
            {
                *value = options[i].0.clone();
            }
        }

        let (px, gap, font) = (size.padding(&t) * 12.0 / 14.0, 8.0, size.font(&t));
        let width = width.unwrap_or_else(|| {
            let widest = options.iter().fold(0.0f32, |w, (_, label)| {
                let range = ui.push_text(label);
                w.max(ui.measure(range, font))
            });
            // Two gaps around the flexible space, plus 1 px of border per side.
            Sizing::Fixed(widest + 2.0 * px + 2.0 * gap + CHEVRON.0 + 2.0)
        });
        let (node, shown) = ui.popup_button_box(&button, (width, size.height(&t), px, gap), |ui| {
            let shown = match current {
                Some(i) => {
                    let text = ui.text(&options[i].1).text_size(font).text_color(t.foreground);
                    text.truncate().node()
                }
                None => ui.text("").text_size(font).truncate().node(),
            };
            ui.spacer();
            chevron(ui);
            shown
        });
        let shown = ui.text_of(shown);

        if button.open {
            ui.ctx.claim_keys(arrows);
        }
        // The arrows move focus into the list, so Escape brings it back.
        ui.popup_dismiss(&mut button, true);
        if button.open {
            let anchor = button.response.last_rect;
            let mut chosen = None;
            let place = Place::Below(anchor);
            let style = |s: Style| s.w(anchor.w);
            ui.menu_panel(place, style, accesskit::Role::ListBox, |ui| {
                for (i, (_, label)) in options.iter().enumerate() {
                    let text = ui.push_text(label);
                    let row = MenuRow {
                        text,
                        checked: Some(Some(i) == current),
                        ..MenuRow::default()
                    };
                    if ui.key(i, |ui| ui.menu_row(row)).clicked {
                        chosen = Some(i);
                    }
                }
            });
            if let Some(i) = chosen {
                button.response.changed = Some(i) != current;
                *value = options[i].0.clone();
                ui.popup_close(&button);
            }
        }
        ui.popup_describe(&button, node, shown, None);
        button.response
    }
}

pub(super) fn chevron(ui: &mut Ui<'_>) {
    let (w, h) = CHEVRON;
    ui.canvas(w, h).paint(|p| {
        let c = p.theme().muted_foreground;
        p.line((1.0, 1.0), (w / 2.0, h - 1.0), 1.5, c);
        p.line((w / 2.0, h - 1.0), (w - 1.0, 1.0), 1.5, c);
    });
}
