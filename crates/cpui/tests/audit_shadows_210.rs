//! Shadow span checks with transparent pixels and narrow clipped strips.

use cpui_render::{Color, Rect, Renderer};

#[test]
fn shadows_match_narrow_strips_on_transparent_backgrounds() {
    for scale in [1.0, 1.25, 2.0] {
        for transparent in [false, true] {
            let mut whole = Renderer::offscreen(320.0, 48.0, scale, Color::hex(0x204060)).unwrap();
            let mut strips = Renderer::offscreen(320.0, 48.0, scale, Color::hex(0x204060)).unwrap();
            whole.set_transparent(transparent);
            strips.set_transparent(transparent);
            for area in [
                Rect::new(2.0, 3.0, 300.0, 30.0),
                Rect::new(-5.0, -4.0, 290.0, 25.0),
                Rect::new(10.0, 4.0, 31.0, 38.0),
                Rect::new(10.0, 4.0, 32.0, 38.0),
                Rect::new(10.0, 4.0, 33.0, 38.0),
            ] {
                for radius in [0.0, 8.0] {
                    for blur in [0.0, 1.0, 6.0] {
                        for opacity in [0.1, 0.5, 1.0] {
                            for covered in [false, true] {
                                for (renderer, sliced) in [(&mut whole, false), (&mut strips, true)]
                                {
                                    renderer.invalidate();
                                    renderer.draw(|frame| {
                                        let covered = covered.then(|| {
                                            frame.covered(Rect::new(6.0, 8.0, 22.0, 26.0), 4.0)
                                        });
                                        frame.rect(
                                            Rect::new(0.0, 0.0, 160.0, 48.0),
                                            Color::hex(0x204060).alpha(0.25),
                                        );
                                        if sliced {
                                            for x in (0..320).step_by(8) {
                                                frame.within(
                                                    Rect::new(x as f32, 0.0, 8.0, 48.0),
                                                    |frame| {
                                                        frame.shadow(
                                                            area,
                                                            radius,
                                                            blur,
                                                            0.0,
                                                            Color::hex(0x123456).alpha(opacity),
                                                            covered,
                                                        );
                                                    },
                                                );
                                            }
                                        } else {
                                            frame.shadow(
                                                area,
                                                radius,
                                                blur,
                                                0.0,
                                                Color::hex(0x123456).alpha(opacity),
                                                covered,
                                            );
                                        }
                                    });
                                }
                                assert!(
                                    whole.snapshot().unwrap().pixels
                                        == strips.snapshot().unwrap().pixels,
                                    "scale {scale}, alpha {transparent}, {area:?}, radius {radius}, blur {blur}, opacity {opacity}, {covered:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
