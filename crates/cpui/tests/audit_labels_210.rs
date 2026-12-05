//! Additional cache compatibility checks.

use cpui::{App, Ui};

#[test]
fn changing_fonts_and_label_membership_matches_a_fresh_context() {
    use cpui::{Context, Offscreen, Theme};
    use cpui_render::{FontSet, FontWeight, FontWeights};

    struct Labels(usize);
    impl App for Labels {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().gap(3).children(|ui| {
                if self.0.is_multiple_of(3) {
                    ui.text("A temporary label before the others").w(90);
                }
                let text = if self.0.is_multiple_of(2) {
                    "中文说明 English with spaces and more words"
                } else {
                    "短文 short"
                };
                let width = if self.0 % 4 < 2 { 62 } else { 110 };
                let clamp = if self.0 % 3 == 1 { 1 } else { 3 };
                ui.text(text).w(width).line_clamp(clamp);
                ui.text(text).w(width + 70);
                if self.0 % 3 == 2 {
                    ui.text("A temporary label after the others").w(90);
                }
            });
        }
    }
    let mut kept = Context::new(Theme::light());
    for scale in [1.0, 1.25, 2.0] {
        for weight in [400, 700, 400] {
            let mut fonts = FontSet::default();
            fonts.weights = FontWeights::uniform(FontWeight(weight));
            let mut out = Offscreen::with_fonts(240.0, 300.0, scale, &fonts).unwrap();
            let mut fresh = Offscreen::with_fonts(240.0, 300.0, scale, &fonts).unwrap();
            for step in 0..12 {
                let mut app = Labels(step);
                kept.frame(&mut out, &mut app);
                Context::new(Theme::light()).frame(&mut fresh, &mut app);
                assert!(
                    out.snapshot().pixels == fresh.snapshot().pixels,
                    "scale {scale}, weight {weight}, step {step}"
                );
            }
        }
    }
}

#[test]
fn retained_plain_label_layouts_match_fresh_layouts_after_content_width_and_target_changes() {
    use cpui::{Context, Offscreen, Theme};

    #[derive(Clone, Copy)]
    struct Labels {
        swap: bool,
        edit: bool,
        width: i32,
    }
    impl App for Labels {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.column().gap(4).children(|ui| {
                let mut labels = [
                    if self.edit {
                        "第二段中文说明文字"
                    } else {
                        "第一段中文说明文字"
                    },
                    "AV kerning and spaces  ",
                ];
                if self.swap {
                    labels.swap(0, 1);
                }
                ui.text(labels[0]).w(self.width);
                ui.rich_text::<()>(|p| {
                    p.text("Rich runs ");
                    p.code("跨行");
                    p.text(" with trailing spaces  ");
                });
                ui.text(labels[1]).text_sm().w(self.width + 15);
            });
        }
    }

    let mut ctx = Context::new(Theme::light());
    for scale in [1.0, 2.0] {
        let mut out = Offscreen::new(200.0, 160.0, scale).unwrap();
        let mut fresh = Offscreen::new(200.0, 160.0, scale).unwrap();
        for (swap, edit, width) in [
            (false, false, 62),
            (false, true, 62),
            (true, true, 110),
            (false, false, 62),
        ] {
            let mut labels = Labels { swap, edit, width };
            ctx.frame(&mut out, &mut labels);
            Context::new(Theme::light()).frame(&mut fresh, &mut labels);
            assert_eq!(out.snapshot().pixels, fresh.snapshot().pixels);
        }
    }
}
