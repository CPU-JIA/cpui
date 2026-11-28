//! Trees.

mod common;

use common::Driver;
use cpui::accesskit::{Node, Role};
use cpui::{App, Key, Ui};

#[derive(Default)]
struct Files {
    selected: Option<&'static str>,
    /// Inserts an item before `src`: open state follows values, not positions.
    extra: bool,
    log: Log,
}

#[derive(Default)]
struct Log {
    changes: u32,
    opened: Option<&'static str>,
    /// Items declared this pass.
    built: Vec<&'static str>,
}

fn leaf(tree: &mut cpui::TreeUi<'_, '_, &'static str>, log: &mut Log, value: &'static str) {
    log.built.push(value);
    let r = tree.item(value, value).show();
    log.changes += u32::from(r.changed());
    if r.submitted() {
        log.opened = Some(value);
    }
}

impl App for Files {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let (extra, log) = (self.extra, &mut self.log);
        log.built.clear();
        ui.column().p(10).w(300).children(|ui| {
            ui.tree(&mut self.selected).children(|tree| {
                if extra {
                    leaf(tree, log, "new.txt");
                }
                let r = tree.item("src", "src").children(|tree| {
                    leaf(tree, log, "main.rs");
                    leaf(tree, log, "lib.rs");
                });
                log.changes += u32::from(r.changed());
                leaf(tree, log, "README.md");
            });
        });
    }
}

impl Driver<Files> {
    fn item(&self, label: &str) -> Node {
        self.node(Role::TreeItem, label)
    }

    fn click_item(&mut self, label: &str) {
        let b = self.item(label).bounds().unwrap();
        self.click_at(((b.x0 + 60.0) as f32, ((b.y0 + b.y1) / 2.0) as f32));
    }

    fn click_arrow(&mut self, label: &str) {
        let b = self.item(label).bounds().unwrap();
        self.click_at(((b.x0 + 12.0) as f32, ((b.y0 + b.y1) / 2.0) as f32));
    }
}

#[test]
fn clicking_selects_and_the_arrow_expands() {
    let mut d = Driver::new(Files::default());
    assert_eq!(
        d.app.log.built,
        ["README.md"],
        "children are not declared while collapsed"
    );
    d.click_item("src");
    assert_eq!((d.app.selected, d.app.log.changes), (Some("src"), 1));
    assert_eq!(
        d.app.log.built,
        ["README.md"],
        "clicking the label selects without expanding"
    );
    d.click_arrow("src");
    assert_eq!(d.app.log.built, ["main.rs", "lib.rs", "README.md"]);
    assert_eq!(
        d.app.selected,
        Some("src"),
        "clicking the arrow keeps the selection"
    );
    d.click_item("lib.rs");
    assert_eq!((d.app.selected, d.app.log.changes), (Some("lib.rs"), 2));
    d.click_item("lib.rs");
    assert_eq!(d.app.log.changes, 2);
}

#[test]
fn double_click_toggles_a_branch_and_activates_an_item() {
    let mut d = Driver::new(Files::default());
    d.click_item("src");
    d.click_item("src");
    assert_eq!(d.app.log.built, ["main.rs", "lib.rs", "README.md"]);
    d.click_item("README.md");
    d.click_item("README.md");
    assert_eq!(d.app.log.opened, Some("README.md"));
}

#[test]
fn expansion_follows_the_value_not_the_position() {
    let mut d = Driver::new(Files::default());
    d.click_arrow("src");
    assert!(d.app.log.built.contains(&"main.rs"));
    d.app.extra = true;
    d.frame();
    assert_eq!(
        d.app.log.built,
        ["new.txt", "main.rs", "lib.rs", "README.md"]
    );
}

#[test]
fn arrow_keys_follow_the_tree_pattern() {
    let mut d = Driver::new(Files::default());
    d.click_item("src");
    d.key(Key::Right);
    assert_eq!(d.app.log.built, ["main.rs", "lib.rs", "README.md"]);
    assert_eq!(d.app.selected, Some("src"));
    d.key(Key::Right);
    assert_eq!(d.app.selected, Some("main.rs"));
    d.key(Key::Down);
    assert_eq!(d.app.selected, Some("lib.rs"));
    d.key(Key::End);
    assert_eq!(d.app.selected, Some("README.md"));
    d.key(Key::Up);
    assert_eq!(d.app.selected, Some("lib.rs"));
    d.key(Key::Left);
    assert_eq!(d.app.selected, Some("src"));
    d.key(Key::Left);
    assert_eq!(d.app.log.built, ["README.md"]);
    d.key(Key::Home);
    assert_eq!(d.app.selected, Some("src"));
    d.key(Key::Down);
    d.key(Key::Enter);
    assert_eq!(d.app.log.opened, Some("README.md"));
}

#[test]
fn assistive_technology_sees_levels_selection_and_expansion() {
    let mut d = Driver::new(Files::default());
    d.click_arrow("src");
    d.click_item("main.rs");
    let src = d.item("src");
    assert_eq!(src.is_expanded(), Some(true));
    assert_eq!(src.level(), Some(1));
    assert_eq!(src.is_selected(), Some(false));
    let main = d.item("main.rs");
    assert_eq!(main.level(), Some(2));
    assert_eq!(main.is_selected(), Some(true));
    assert_eq!(
        main.is_expanded(),
        None,
        "an item without children reports no expanded state"
    );
    let nodes = d.ctx.accessibility().nodes;
    assert!(nodes.iter().any(|(_, n)| n.role() == Role::Tree));
}
