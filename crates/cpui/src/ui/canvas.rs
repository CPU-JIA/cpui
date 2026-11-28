//! `Ui::canvas`, recorded draw commands, and `Ui::custom`, drawn by `App::paint`.

use std::fmt::Display;
use std::ops::Range;

use super::{CustomOptions, Kind, Painter, Response, Ui};
use crate::element::Content;
use crate::input::{Key, KeySet};
use crate::style::{Length, Sizing, Style};

impl<'a> Ui<'a> {
    /// A canvas `width` by `height`, drawn with [`Canvas::paint`]. A plain length is a fixed size,
    /// as in `ui.canvas(Sizing::FILL, 40)`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::{Rect, Sizing};
    /// # let fraction = 0.6;
    /// # cpui::doctest::show(move |ui| {
    /// ui.canvas(Sizing::FILL, 8).paint(|p| {
    ///     let (w, h) = p.size();
    ///     let accent = p.theme().accent;
    ///     p.rounded(Rect::new(0.0, 0.0, w * fraction, h), 4.0, accent);
    /// });
    /// # });
    /// ```
    pub fn canvas(
        &mut self,
        width: impl Into<Sizing>,
        height: impl Into<Sizing>,
    ) -> Canvas<'_, 'a> {
        Canvas {
            ui: self,
            width: width.into(),
            height: height.into(),
            focusable: false,
            keys: KeySet::of(&[]),
            radius: 0.0,
            role: None,
            label: None,
            value: None,
            range: None,
        }
    }

    /// An area that [`crate::App::paint`] draws directly with a [`cpui_render::Frame`]. Use it
    /// when an area needs the full drawing API or has a lot of content. `tag` is passed back
    /// when painting to tell the areas apart.
    ///
    /// It is redrawn every frame by default. With [`CustomOptions::revision`] it is redrawn only
    /// when the revision or its position changes.
    ///
    /// # Examples
    ///
    /// ```
    /// use cpui::{App, Color, CustomOptions, Frame, Rect, Sizing, Ui};
    ///
    /// struct Chart {
    ///     version: u64,
    /// }
    ///
    /// impl App for Chart {
    ///     fn ui(&mut self, ui: &mut Ui<'_>) {
    ///         let options = CustomOptions::new().revision(self.version);
    ///         ui.custom(0, Sizing::FILL, 120, options);
    ///     }
    ///
    ///     fn paint(&mut self, _tag: u32, frame: &mut Frame<'_>, rect: Rect) {
    ///         frame.rounded(rect, 6.0, Color::hex(0x2563eb));
    ///     }
    /// }
    /// # cpui::doctest::run(Chart { version: 1 });
    /// ```
    pub fn custom(
        &mut self,
        tag: u32,
        width: impl Into<Sizing>,
        height: impl Into<Sizing>,
        options: CustomOptions,
    ) -> Response {
        let id = self.next_id(Kind::Custom);
        let response = self.respond(id);
        let style = Style::default().w(width).h(height);
        let node = self.leaf(
            style,
            (0.0, 0.0),
            Content::Custom {
                key: tag,
                revision: options.revision,
            },
        );
        self.ctx.widgets.push((id, node));
        if options.opaque {
            self.ctx.opaque.push(node);
        }
        response
    }
}

/// A canvas being declared; created by [`Ui::canvas`].
///
/// # Examples
///
/// ```
/// # use cpui::Rect;
/// # cpui::doctest::show(move |ui| {
/// ui.canvas(16, 16).paint(|p| {
///     let accent = p.theme().accent;
///     p.rounded(Rect::new(0.0, 0.0, 16.0, 16.0), 8.0, accent);
/// });
/// # });
/// ```
#[must_use = "a canvas is placed by `paint`"]
pub struct Canvas<'u, 'a> {
    ui: &'u mut Ui<'a>,
    width: Sizing,
    height: Sizing,
    focusable: bool,
    /// Taken from the rest of the window while it has focus.
    keys: KeySet,
    radius: f32,
    /// How it is described to assistive technology; not at all unless one of these is set.
    role: Option<accesskit::Role>,
    label: Option<Range<u32>>,
    value: Option<Range<u32>>,
    range: Option<(f64, f64, f64)>,
}

impl Canvas<'_, '_> {
    /// Takes keyboard focus: it is a Tab stop, a press focuses it, and while focused from the
    /// keyboard it shows the theme's focus ring around its box. [`Response::focused`] tells
    /// whether it has focus. Disabled, it takes none.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::{Key, Rect};
    /// # let mut level = 3_u32;
    /// # cpui::doctest::show(move |ui| {
    /// let meter = ui.canvas(100, 12).focusable().keys(&[Key::Left, Key::Right]).paint(|p| {
    ///     let accent = p.theme().accent;
    ///     p.rect(Rect::new(0.0, 0.0, level as f32 * 10.0, 12.0), accent);
    /// });
    /// if ui.key_pressed_on(&meter, Key::Right) {
    ///     level = (level + 1).min(10);
    /// }
    /// # });
    /// ```
    pub fn focusable(mut self) -> Self {
        self.focusable = true;
        self
    }

    /// Keys the canvas handles while it has focus, read with [`Ui::key_pressed_on`]; the rest
    /// of the window, through [`Ui::key_pressed`], no longer sees them then. Also makes it
    /// [focusable](Self::focusable).
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::Key;
    /// # let mut on = false;
    /// # cpui::doctest::show(move |ui| {
    /// let lamp = ui.canvas(16, 16).keys(&[Key::Space, Key::Enter]).paint(|_| {});
    /// if lamp.clicked() || ui.key_pressed_on(&lamp, Key::Space) {
    ///     on = !on;
    /// }
    /// # });
    /// ```
    pub fn keys(mut self, keys: &[Key]) -> Self {
        self.focusable = true;
        self.keys = self.keys.union(KeySet::of(keys));
        self
    }

    /// What assistive technology is told the canvas is: a slider, a meter, a button. Without
    /// one, a canvas given a name or a value is an image.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::Key;
    /// # use cpui::accesskit::Role;
    /// # let stars = 3;
    /// # cpui::doctest::show(move |ui| {
    /// ui.canvas(100, 20)
    ///     .keys(&[Key::Left, Key::Right])
    ///     .aria_role(Role::Slider)
    ///     .aria_label("Rating")
    ///     .aria_range(stars as f64, 0.0, 5.0)
    ///     .paint(|_| {});
    /// # });
    /// ```
    pub fn aria_role(mut self, role: accesskit::Role) -> Self {
        self.role = Some(role);
        self
    }

    /// The name assistive technology reads.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.canvas(120, 40).aria_label("Sales this week").paint(|_| {});
    /// # });
    /// ```
    pub fn aria_label(mut self, text: impl Display) -> Self {
        self.label = Some(self.ui.push_text(text));
        self
    }

    /// The value assistive technology reads, as text: "3 of 5 stars".
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::accesskit::Role;
    /// # cpui::doctest::show(move |ui| {
    /// ui.canvas(100, 20).aria_role(Role::Slider).aria_value("3 of 5 stars").paint(|_| {});
    /// # });
    /// ```
    pub fn aria_value(mut self, text: impl Display) -> Self {
        self.value = Some(self.ui.push_text(text));
        self
    }

    /// A numeric value between `min` and `max`, for a slider, meter or progress. Assistive
    /// technology steps a slider with the arrow keys, so take those with [`keys`](Self::keys).
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::accesskit::Role;
    /// # cpui::doctest::show(move |ui| {
    /// ui.canvas(80, 8).aria_role(Role::Meter).aria_range(0.4, 0.0, 1.0).paint(|_| {});
    /// # });
    /// ```
    pub fn aria_range(mut self, value: f64, min: f64, max: f64) -> Self {
        self.range = Some((value, min, max));
        self
    }

    /// The corner radius of the box, which its focus ring follows.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.canvas(24, 24).focusable().rounded(12).paint(|_| {});
    /// # });
    /// ```
    pub fn rounded(mut self, radius: impl Length) -> Self {
        self.radius = radius.px().max(0.0);
        self
    }

    /// Places the canvas and returns its interaction result. `draw` runs immediately and records
    /// drawing commands with a [`Painter`], which are drawn at the canvas's position after
    /// layout.
    ///
    /// The canvas is not redrawn while the recorded commands match the previous frame's.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::Rect;
    /// # cpui::doctest::show(move |ui| {
    /// let dot = ui.canvas(12, 12).paint(|p| {
    ///     let color = if p.response().hovered() {
    ///         p.theme().accent
    ///     } else {
    ///         p.theme().border_strong
    ///     };
    ///     p.rounded(Rect::new(0.0, 0.0, 12.0, 12.0), 6.0, color);
    /// });
    /// if dot.clicked() {
    ///     // Toggle something.
    /// }
    /// # });
    /// ```
    pub fn paint(self, draw: impl FnOnce(&mut Painter<'_>)) -> Response {
        let ui = self.ui;
        let id = ui.next_id(Kind::Canvas);
        let mut response = ui.respond(id);
        if self.focusable {
            (response.focused, response.ring) = ui.take_focus(id, self.keys);
        }
        let size = ui.ctx.full_rect_of(id).map_or((0.0, 0.0), |r| (r.w, r.h));
        let start = ui.ctx.cmds.len() as u32;
        let ctx = &mut *ui.ctx;
        let (cmds, strings, theme) = (&mut ctx.cmds, &mut ctx.strings, &ctx.theme);
        let mut painter = Painter {
            cmds,
            strings,
            renderer: ui.renderer,
            theme,
            size,
            response,
            opaque: false,
        };
        draw(&mut painter);
        let opaque = painter.opaque;
        let cmds = start..ui.ctx.cmds.len() as u32;
        let theme = ui.ctx.theme;
        let style = Style::default().w(self.width).h(self.height).rounded(self.radius);
        let style = style.focus_ring(&theme, response.ring);
        let node = ui.leaf(style, (0.0, 0.0), Content::Drawing { cmds, size });
        ui.ctx.widgets.push((id, node));
        if self.focusable && !ui.disabled {
            ui.focus_order(id, node);
        }
        let described = self.role.is_some()
            || self.label.is_some()
            || self.value.is_some()
            || self.range.is_some();
        if described {
            let role = self.role.unwrap_or(accesskit::Role::Image);
            let disabled = ui.disabled;
            let access = ui.describe(id, node, role);
            access.label = self.label.unwrap_or(0..0);
            access.value = self.value.unwrap_or(0..0);
            access.numeric = self.range.map(|(value, min, max)| (value, min, max, None));
            access.disabled = disabled;
        }
        if opaque {
            ui.ctx.opaque.push(node);
        }
        response
    }
}
