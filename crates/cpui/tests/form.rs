//! Form fields and required marks.

use cpui::accesskit::Role;
use cpui::{App, Context, Offscreen, Theme, Ui};

#[derive(Default)]
struct Signup {
    name: String,
    note: String,
}

impl App for Signup {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.form().children(|ui| {
            ui.field("名字").required().children(|ui| {
                ui.text_input(&mut self.name);
            });
            ui.field("备注").children(|ui| {
                ui.text_input(&mut self.note);
            });
        });
    }
}

#[test]
fn required_fields_mark_their_control() {
    let mut target = Offscreen::new(400.0, 200.0, 1.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let mut app = Signup::default();
    ctx.frame(&mut target, &mut app);
    ctx.frame(&mut target, &mut app);
    let tree = ctx.accessibility();
    let inputs: Vec<_> = (tree.nodes.iter())
        .filter(|(_, n)| n.role() == Role::TextInput)
        .map(|(_, n)| (n.label().unwrap_or_default().to_owned(), n.is_required()))
        .collect();
    assert_eq!(inputs, [("名字".into(), true), ("备注".into(), false)]);
    let star = (tree.nodes.iter()).any(|(_, n)| n.value() == Some("*") || n.label() == Some("*"));
    assert!(!star, "the asterisk is not read out on its own");
}
