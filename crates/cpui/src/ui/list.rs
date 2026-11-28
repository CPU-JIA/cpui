//! Virtual list: only visible rows are built, laid out and drawn.

use super::{Kind, Response, Ui};
use crate::element::Content;
use crate::id::Id;
use crate::style::{Length, Sizing, Style};

impl<'a> Ui<'a> {
    /// A virtual list of `count` rows of equal height. [`List::show`] declares the visible rows.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100_000).row_height(28).fill().show(|ui, row| {
    ///     ui.text(format_args!("Row {}", row + 1));
    /// });
    /// # });
    /// ```
    pub fn list(&mut self, count: usize) -> List<'_, 'a> {
        let row_height = self.ctx.theme.row_height;
        List {
            ui: self,
            count,
            row_height,
            style: Style::column().w_fill(),
        }
    }

    /// Calls `row` for visible rows only, keyed by index. With `hit`, the list takes the pointer
    /// below its rows. Returns the list's id and the start of the row widgets in `widgets`.
    pub(crate) fn virtual_list(
        &mut self,
        count: usize,
        row_height: f32,
        style: Style,
        hit: bool,
        mut row: impl FnMut(&mut Ui<'a>, usize),
    ) -> (Id, usize) {
        let id = self.next_id(Kind::List);
        let state = self.scroll_state(id);
        let (offset, viewport) = (state.offset, state.viewport);
        let viewport = if viewport > 0.0 {
            viewport
        } else {
            self.renderer.logical_size().1
        };
        // Negative values and NaN become 0.
        let first = ((offset / row_height).floor() as usize).min(count);
        let last = (((offset + viewport) / row_height).ceil() as usize + 1).min(count);

        let node = self.open(
            Style {
                clip: true,
                gap: 0.0,
                ..style
            },
            Content::Box,
        );
        self.ctx.tree.nodes[node as usize].scroll = offset;
        self.ctx.scrollers.push((id, node));
        if hit {
            self.ctx.widgets.push((id, node));
        }
        let widgets = self.ctx.widgets.len();
        self.leaf(
            Style::default().h(first as f32 * row_height),
            (0.0, 0.0),
            Content::Box,
        );
        let single_line = std::mem::replace(&mut self.single_line, true);
        for index in first..last {
            self.open(Style::row().w_fill().h(row_height), Content::Box);
            self.nested(id.with(index), |ui| row(ui, index));
            self.ctx.tree.close();
        }
        self.single_line = single_line;
        self.leaf(
            Style::default().h((count - last) as f32 * row_height),
            (0.0, 0.0),
            Content::Box,
        );
        self.scrollbar(id, state);
        self.ctx.tree.close();
        (id, widgets)
    }
}

/// A virtual list being declared; created by [`Ui::list`]. It fills its container's width by
/// default.
///
/// # Examples
///
/// ```
/// # cpui::doctest::show(move |ui| {
/// ui.list(1000).row_height(24).h(240).show(|ui, row| {
///     ui.text(format_args!("Line {}", row + 1));
/// });
/// # });
/// ```
#[must_use = "a list is placed by `show`"]
pub struct List<'u, 'a> {
    ui: &'u mut Ui<'a>,
    count: usize,
    row_height: f32,
    style: Style,
}

impl<'a> List<'_, 'a> {
    /// The row height in logical pixels. The default is the theme's row height.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).row_height(20).h(200).show(|ui, row| {
    ///     ui.text(row).text_sm();
    /// });
    /// # });
    /// ```
    pub fn row_height(mut self, height: impl Length) -> Self {
        self.row_height = height.px().max(1.0);
        self
    }

    /// The width; a plain length is a fixed width.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).w(160).h(200).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn w(mut self, width: impl Into<Sizing>) -> Self {
        self.style = self.style.w(width);
        self
    }

    /// The height; a plain length is a fixed height.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).h(240).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn h(mut self, height: impl Into<Sizing>) -> Self {
        self.style = self.style.h(height);
        self
    }

    /// Takes the remaining height.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.column().fill().children(|ui| {
    ///     ui.heading("Log");
    ///     ui.list(500).h_fill().show(|ui, row| {
    ///         ui.text(row);
    ///     });
    /// });
    /// # });
    /// ```
    pub fn h_fill(mut self) -> Self {
        self.style = self.style.h_fill();
        self
    }

    /// Takes the remaining width and height.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(500).fill().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn fill(mut self) -> Self {
        self.style = self.style.fill();
        self
    }

    /// A 1 logical pixel border in the theme's [`border`](crate::Theme::border) color.
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).h(200).bordered().rounded_md().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn bordered(mut self) -> Self {
        self.style = self.style.border(1, self.ui.ctx.theme.border);
        self
    }

    /// The theme's control [`radius`](crate::Theme::radius).
    ///
    /// # Examples
    ///
    /// ```
    /// # cpui::doctest::show(move |ui| {
    /// ui.list(100).h(200).bordered().rounded_md().show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn rounded_md(mut self) -> Self {
        self.style = self.style.rounded(self.ui.ctx.theme.radius);
        self
    }

    /// Replaces the list's style with `style`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use cpui::Style;
    /// # cpui::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// let framed = Style::column().w_fill().h(200).border(1, t.border).rounded(t.radius);
    /// ui.list(50).style(framed).show(|ui, row| {
    ///     ui.text(row);
    /// });
    /// # });
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Places the list and returns its interaction result. `row` is called only for the visible
    /// rows, each keyed by its index. At any scroll position only one screen of rows is built,
    /// laid out and drawn.
    ///
    /// As with containers, the pointer over a widget in a row counts as over the list. Pass the
    /// result to [`Ui::context_menu`] for a context menu on the list.
    ///
    /// # Examples
    ///
    /// ```
    /// # let names = ["Alpha", "Beta", "Gamma"];
    /// # cpui::doctest::show(move |ui| {
    /// let list = ui.list(names.len()).h(120).show(|ui, row| {
    ///     ui.text(names[row]);
    /// });
    /// ui.context_menu(&list).children(|ui| {
    ///     ui.menu_item("Copy all");
    /// });
    /// # });
    /// ```
    pub fn show(self, row: impl FnMut(&mut Ui<'a>, usize)) -> Response {
        let ui = self.ui;
        let live = !ui.disabled;
        let (id, widgets) = ui.virtual_list(self.count, self.row_height, self.style, live, row);
        let mut response = ui.respond(id);
        response.hovered = live && ui.within(id, widgets, ui.ctx.hot);
        response.pressed = live && ui.within(id, widgets, ui.ctx.active);
        response.secondary_clicked = live && ui.within(id, widgets, ui.ctx.secondary);
        response
    }
}
