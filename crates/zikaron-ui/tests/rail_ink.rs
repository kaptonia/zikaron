use zikaron_ui::egui::{self, pos2, vec2, Color32, Rect};
use zikaron_ui::palette::{set_blend, C, DARK, LIGHT};
use zikaron_ui::{covers, icons::Glyph, rail};

const SCREEN: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1180.0, 760.0) };

fn colours(out: &egui::FullOutput) -> Vec<(String, Color32)> {
    fn walk(s: &egui::Shape, out: &mut Vec<(String, Color32)>) {
        match s {
            egui::Shape::Text(x) => {
                let job = x.galley.job.sections.first().map(|s| s.format.color).unwrap_or(Color32::PLACEHOLDER);
                let laid = if job == Color32::PLACEHOLDER { x.fallback_color } else { job };
                out.push((x.galley.job.text.clone(), x.override_text_color.unwrap_or(laid)));
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut v = Vec::new();
    for c in &out.shapes {
        walk(&c.shape, &mut v);
    }
    v
}

fn drawn(blend: f32, at: Option<egui::Pos2>, f: impl Fn(&mut egui::Ui)) -> Vec<(String, Color32)> {
    set_blend(blend);
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let mut last = Vec::new();
    for k in 0..6 {
        let events = at.map(egui::Event::PointerMoved).into_iter().collect();
        let input = egui::RawInput { screen_rect: Some(SCREEN), time: Some(1.0 + k as f64), events, ..Default::default() };
        last = colours(&ctx.run_ui(input, |ui| {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(10.0, 50.0), vec2(196.0, 700.0))));
            f(&mut child);
        }));
    }
    set_blend(0.0);
    last
}

fn the_rail(ui: &mut egui::Ui) {
    let _ = rail::id_chip(ui, "name", "kind");
    let _ = rail::nav(ui, &[rail::Line::Group(Some("group")), rail::Line::Item { glyph: Glyph::Ledger, label: "row", count: 0 }], None);
    let _ = rail::foot_item(ui, Glyph::Lock, "lock", false, "keys");
    let _ = rail::status(ui, "last read", rail::Voice::Quiet, None, rail::Sync::Idle, "read again");
}

fn the_wizard(ui: &mut egui::Ui) {
    let step = |label, done, reachable| covers::Step { label, done, reachable };
    let _ = covers::steps(ui, &[step("passed over", false, true), step("here", false, false), step("ahead", false, false)], 1);
    let _ = covers::exit_item(ui, "exit", "esc", true);
}

fn of(seen: &[(String, Color32)], words: &str) -> Color32 {
    seen.iter().find(|(w, _)| w == words).unwrap_or_else(|| panic!("{words} is drawn: {seen:?}")).1
}

#[test]
fn the_quiet_words_of_both_side_panels_take_one_ink_in_the_light_look_and_keep_theirs_in_the_dark() {
    let ink = |table: &[Color32], k: C| table[k as usize];
    let light = drawn(0.0, None, the_rail);
    let dark = drawn(1.0, None, the_rail);
    for words in ["kind", "group", "keys", "last read"] {
        assert_eq!(of(&light, words), ink(&LIGHT, C::Ink2), "{words} in the light look");
        assert_eq!(of(&dark, words), ink(&DARK, C::Ink2), "{words} in the dark look");
    }
    let light = drawn(0.0, None, the_wizard);
    let dark = drawn(1.0, None, the_wizard);
    for words in ["passed over", "1", "ahead", "3", "esc"] {
        assert_eq!(of(&light, words), ink(&LIGHT, C::Ink2), "{words} in the light look");
        assert_eq!(of(&dark, words), ink(&DARK, C::Ink3), "{words} in the dark look");
    }
    let over = Some(pos2(80.0, 66.0));
    assert_eq!(of(&drawn(0.0, over, the_wizard), "passed over"), ink(&LIGHT, C::Ink), "a step that can be gone back to answers the pointer in the light look");
    assert_eq!(of(&drawn(1.0, over, the_wizard), "passed over"), ink(&DARK, C::Ink2), "and in the dark look as before");
}
