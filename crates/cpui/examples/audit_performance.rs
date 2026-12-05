//! Offscreen shadow and wrapped-label timings; reports p50 and p95 milliseconds.

use std::hint::black_box;
use std::time::Instant;

use cpui::{App, Color, Context, Frame, Offscreen, Rect, Sizing, Theme, Ui};
use cpui_render::Renderer;

const WARMUP: usize = 25;
const SAMPLES: usize = 120;

fn time(label: &str, mut frame: impl FnMut(usize) -> Instant) {
    for i in 0..WARMUP {
        black_box(frame(i));
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    for i in WARMUP..WARMUP + SAMPLES {
        let started = frame(i);
        samples.push(started.elapsed().as_secs_f64() * 1e3);
    }
    samples.sort_by(f64::total_cmp);
    println!("{label}: {:.3} {:.3}", samples[59], samples[113]);
}

fn shadow(frame: &mut Frame<'_>, count: usize, draw_shadow: bool, draw_cards: bool) {
    for i in 0..count {
        let rect = if count == 1 {
            Rect::new(24.0, 24.0, 952.0, 752.0)
        } else {
            let i = i as f32;
            Rect::new(i * 53.0 % 900.0, i * 71.0 % 700.0, 92.0, 34.0)
        };
        let radius = 14.0;
        if draw_shadow {
            frame.shadow(rect, radius, 6.0, 3.0, Color::hex(0).alpha(0.18), None);
        }
        if draw_cards {
            frame.rounded(rect, radius, Color::hex(0xffffff));
        }
    }
}

struct Cards(bool);
impl App for Cards {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.custom_area(1, Sizing::FILL, Sizing::FILL).revision(1);
    }
    fn paint(&mut self, _: u32, frame: &mut Frame<'_>, _: Rect) {
        shadow(frame, 800, self.0, true);
    }
}

#[derive(Clone, Copy)]
enum Corpus {
    Chinese,
    Distinct,
    Mixed,
    Latin,
}

struct Texts {
    corpus: Corpus,
    change: bool,
    resize: bool,
    tick: usize,
}
impl App for Texts {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let width = if self.resize && self.tick.is_multiple_of(2) {
            216
        } else {
            260
        };
        let changed = if self.change { self.tick } else { 0 };
        ui.column().gap(2).children(|ui| {
            for row in 0..2000 {
                match self.corpus {
                    Corpus::Chinese => {
                        ui.text("这是一段需要换行的中文说明文字，用来测量每字符换行及测量成本。").w(width);
                    }
                    Corpus::Distinct => {
                        ui.text(format_args!("这是一段需要换行的中文说明文字，用来测量每字符换行及测量成本。第{row}行{changed}")).w(width);
                    }
                    Corpus::Mixed => {
                        ui.text("这是一段 Rust 文字，含 ASCII 和中文，以及末尾空格。  ").w(width);
                    }
                    Corpus::Latin => {
                        ui.text("A folded paragraph with natural spaces, kerning, and trailing whitespace.  ").w(width);
                    }
                }
            }
        });
    }
}

fn main() {
    let group = std::env::args().nth(1).unwrap_or_default();
    if group == "shadow" || group.is_empty() {
        for (name, count) in [("shadow-1", 1), ("shadow-800", 800)] {
            let mut r = Renderer::offscreen(1000.0, 800.0, 2.0, Color::hex(0x555555))
                .unwrap()
                .with_threads(1);
            time(name, |_| {
                r.invalidate();
                let start = Instant::now();
                assert!(r.draw(|f| shadow(f, count, true, false)));
                start
            });
        }
        for (name, enabled) in [("frame-cards-shadow", true), ("frame-cards-only", false)] {
            let mut target = Offscreen::new(1000.0, 800.0, 2.0).unwrap().with_threads(1);
            let mut ctx = Context::new(Theme::light());
            let mut app = Cards(enabled);
            time(name, |_| {
                target.invalidate();
                let start = Instant::now();
                assert!(ctx.frame(&mut target, &mut app).drawn);
                start
            });
        }
    }
    if group == "text" || group.is_empty() {
        for (name, corpus, change, resize) in [
            ("text-cjk-steady", Corpus::Chinese, false, false),
            ("text-cjk-unique", Corpus::Distinct, false, false),
            ("text-cjk-edited", Corpus::Distinct, true, false),
            ("text-cjk-resize", Corpus::Distinct, false, true),
            ("text-mixed", Corpus::Mixed, false, false),
            ("text-latin", Corpus::Latin, false, false),
        ] {
            let mut target = Offscreen::new(1000.0, 800.0, 1.0).unwrap().with_threads(1);
            let mut ctx = Context::new(Theme::light());
            let mut app = Texts {
                corpus,
                change,
                resize,
                tick: 0,
            };
            time(name, |i| {
                app.tick = i;
                let start = Instant::now();
                let out = black_box(ctx.frame(&mut target, &mut app));
                if i >= WARMUP && !change && !resize {
                    assert_eq!(out.damaged, 0.0);
                }
                start
            });
        }
    }
}
