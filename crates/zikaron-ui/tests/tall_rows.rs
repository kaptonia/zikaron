use zikaron_ui::card::{self, Form, Show, Value};
use zikaron_ui::egui::{self, Pos2, Rect};
use zikaron_ui::layer::Amount;
use zikaron_ui::mark::Mark;
use zikaron_ui::{button, fields, icons};

const LINES: &str = "first line\nsecond line\nthird line\nfourth line\nfifth line\nlast line";
const NEXT: &str = "the next row";
const LONG: &str = "one line of words that goes on and on and on, far past what the width of this row can hold beside its own title, and on and on";

#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    Page,
    Sheet,
}

struct Seen {
    texts: Vec<(String, Rect)>,
    row: Rect,
    under: f32,
    passes: usize,
}

impl Seen {
    fn of(&self, has: &str) -> Option<&(String, Rect)> {
        self.texts.iter().find(|(s, _)| s.contains(has))
    }
}

fn dressed() -> egui::Context {
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    ctx
}

fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, Rect)> {
    fn walk(s: &egui::Shape, all: &mut Vec<(String, Rect)>) {
        match s {
            egui::Shape::Text(t) if !t.galley.text().is_empty() => all.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()))),
            egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, all)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    shapes.iter().for_each(|c| walk(&c.shape, &mut all));
    all
}

fn once(ctx: &egui::Context, on: On, w: f32, first: impl FnMut(&mut egui::Ui, &mut Form)) -> Seen {
    after(0.5, ctx, on, w, first)
}

fn after(dt: f64, ctx: &egui::Context, on: On, w: f32, mut first: impl FnMut(&mut egui::Ui, &mut Form)) -> Seen {
    let t = ctx.input(|i| i.time) + dt;
    let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1180.0, 900.0))), time: Some(t), ..Default::default() };
    input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(2.0);
    let (mut row, mut under) = (Rect::NOTHING, 0.0);
    let out = ctx.run_ui(input, |root| {
        egui::CentralPanel::default().show_inside(root, |ui| {
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(ui.cursor().min, egui::vec2(w, 800.0))));
            let mut draw = |ui: &mut egui::Ui, f: &mut Form| {
                let from = ui.cursor().min;
                first(ui, f);
                under = ui.cursor().min.y;
                row = Rect::from_min_max(from, egui::pos2(from.x + w, under));
                let _ = f.info(ui, NEXT, Show::Text("one"));
            };
            match on {
                On::Page => card::form(ui, &mut draw),
                On::Sheet => fields::rows(ui, &mut draw),
            }
        });
    });
    Seen { texts: texts(&out.shapes), row, under, passes: out.platform_output.num_completed_passes }
}

fn settled(on: On, w: f32, mut first: impl FnMut(&mut egui::Ui, &mut Form)) -> Seen {
    let ctx = dressed();
    let mut seen = once(&ctx, on, w, &mut first);
    for _ in 0..8 {
        seen = once(&ctx, on, w, &mut first);
    }
    seen
}

fn keeps_off(name: &str, on: On, first: impl FnMut(&mut egui::Ui, &mut Form)) {
    let s = settled(on, 640.0, first);
    let (_, words) = s.of("last line").unwrap_or_else(|| panic!("{name} on {on:?}: the last line is drawn: {:?}", s.texts));
    assert!(words.height() > 80.0, "{name} on {on:?}: six lines drawn: {words:?}");
    assert!(words.bottom() <= s.under + 0.1, "{name} on {on:?}: the words end at {} and the next row starts at {}; victim: a seller who cannot read the deposit under a listing's description", words.bottom(), s.under);
    assert!(words.top() >= s.row.top() - 0.1, "{name} on {on:?}: the words start inside their row: {words:?} in {:?}", s.row);
    assert_eq!(s.passes, 1, "{name} on {on:?}: a row at rest is laid out once");
}

const BOTH: [On; 2] = [On::Page, On::Sheet];

#[test]
fn a_value_of_several_lines_keeps_off_the_next_row() {
    keeps_off("info", On::Page, |ui, f| drop(f.info(ui, "Description", Show::Text(LINES))));
}

#[test]
fn a_value_of_several_lines_in_a_sheet_keeps_off_the_next_row() {
    keeps_off("info", On::Sheet, |ui, f| drop(f.info(ui, "Description", Show::Text(LINES))));
}

#[test]
fn a_marked_value_of_several_lines_keeps_off_the_next_row() {
    let amount = Amount::new(LINES, LINES);
    for on in BOTH {
        keeps_off("mark", on, |ui, f| drop(f.info(ui, "Description", Show::Mark(Mark::Warn, LINES))));
        keeps_off("marked amount", on, |ui, f| drop(f.info(ui, "Description", Show::MarkAmount(Mark::Warn, &amount))));
    }
}

#[test]
fn an_empty_states_words_of_several_lines_keep_off_the_next_row() {
    for on in BOTH {
        keeps_off("empty", on, |ui, f| drop(f.info(ui, "Description", Show::Empty(LINES))));
    }
}

#[test]
fn info_words_of_several_lines_keep_off_the_next_row() {
    for on in BOTH {
        keeps_off("info_words", on, |ui, f| f.info_words(ui, "Description", LINES));
    }
}

#[test]
fn words_of_several_lines_with_no_title_keep_off_the_next_row() {
    for on in BOTH {
        keeps_off("alone", on, |ui, f| drop(f.info(ui, "", Show::Text(LINES))));
        keeps_off("alone, empty", on, |ui, f| drop(f.info(ui, "", Show::Empty(LINES))));
    }
}

#[test]
fn whatever_draws_several_lines_in_a_row_keeps_off_the_next_row() {
    for on in BOTH {
        keeps_off("mono", on, |ui, f| drop(f.info(ui, "Description", Show::Mono(LINES))));
        keeps_off("copy", on, |ui, f| drop(f.info(ui, "Description", Show::Copy(LINES))));
        keeps_off("copy as", on, |ui, f| drop(f.info(ui, "Description", Show::CopyAs(LINES, "x"))));
        keeps_off("row value", on, |ui, f| drop(f.row(ui, "Description", "", Value::Text(LINES))));
        keeps_off("row that opens", on, |ui, f| drop(f.go(ui, "Description", LINES, true, "")));
        keeps_off("value beside a key", on, |ui, f| drop(f.act_value(ui, "Description", "", LINES, button::Key::new("Change", button::Role::Secondary))));
        keeps_off("a home's own label", on, |ui, f| f.with(ui, "Description", "", |ui| drop(ui.label(LINES))));
        keeps_off("title", on, |ui, f| drop(f.act(ui, LINES, "", button::Key::new("Change", button::Role::Secondary))));
        keeps_off("small words", on, |ui, f| drop(f.act(ui, "Description", LINES, button::Key::new("Change", button::Role::Secondary))));
    }
}

#[test]
fn a_row_gives_its_height_back_when_its_words_are_one_line_again() {
    for on in BOTH {
        let ctx = dressed();
        let mut heights = Vec::new();
        for words in ["one", LINES, "one"] {
            let mut h = 0.0;
            for _ in 0..8 {
                h = once(&ctx, on, 640.0, |ui, f| drop(f.row(ui, "Description", "", Value::Text(words)))).row.height();
            }
            heights.push(h);
        }
        assert!(heights[1] > heights[0] + 10.0, "{on:?}: taller for six lines: {heights:?}");
        assert_eq!(heights[0], heights[2], "{on:?}: {heights:?}");
    }
}

#[test]
fn a_row_scrolled_out_of_sight_keeps_its_height() {
    for on in BOTH {
        let ctx = dressed();
        let mut heights = Vec::new();
        for seen in [true, false, true] {
            for _ in 0..8 {
                let s = once(&ctx, on, 640.0, |ui, f| {
                    let clip = ui.clip_rect();
                    if !seen {
                        ui.set_clip_rect(Rect::NOTHING);
                    }
                    let _ = f.row(ui, "Description", "", Value::Text(LINES));
                    ui.set_clip_rect(clip);
                });
                heights.push(s.row.height());
            }
        }
        assert!(heights[0] > 80.0 && heights.iter().all(|h| *h == heights[0]), "{on:?}: a page that jumps as it scrolls: {heights:?}");
    }
}

#[test]
fn a_line_that_rolls_to_its_next_words_leaves_the_row_as_it_is() {
    for on in BOTH {
        let ctx = dressed();
        let mut heights = Vec::new();
        for n in 0..24 {
            let words = if n < 6 { "12" } else { "13" };
            let s = after(0.03, &ctx, on, 640.0, |ui, f| {
                f.with(ui, "Description", "", |ui| {
                    let (line, _) = ui.allocate_exact_size(egui::vec2(60.0, 30.0), egui::Sense::hover());
                    zikaron_ui::paint::rolling(ui, egui::Id::new("roll"), line, words, egui::FontId::proportional(24.0), egui::Color32::BLACK);
                })
            });
            heights.push(s.row.height());
        }
        assert!(heights.iter().all(|h| *h == heights[0]), "{on:?}: a row that jumps while its figure rolls: {heights:?}");
    }
}

#[test]
fn one_line_keeps_its_place_and_its_row_as_it_was() {
    for (on, h) in [(On::Page, 56.0), (On::Sheet, 48.0)] {
        for show in [Show::Text("plain"), Show::Empty("plain"), Show::Mark(Mark::Ok, "plain")] {
            let s = settled(on, 640.0, |ui, f| drop(f.info(ui, "Description", show)));
            let (title, words) = (s.of("Description").expect("the title").1, s.of("plain").expect("the words").1);
            assert_eq!(s.row.height(), h, "{on:?} {show:?}");
            assert!(words.left() > title.right(), "{on:?} {show:?}: beside the title");
            assert!((words.center().y - s.row.center().y).abs() < 1.0 && (title.center().y - s.row.center().y).abs() < 1.0, "{on:?} {show:?}: on the row's middle line");
        }
    }
    let s = settled(On::Page, 640.0, |ui, f| drop(f.info(ui, "Description", Show::Text(LONG))));
    assert_eq!(s.row.height(), 56.0, "one long line on a page keeps the row's height");
    assert!(s.of("one line of words").is_some_and(|(w, _)| w.ends_with('\u{2026}')), "and is cut short: {:?}", s.texts);
    let s = settled(On::Sheet, 640.0, |ui, f| drop(f.info(ui, "Description", Show::Text(LONG))));
    assert!(s.of("one line of words").is_some_and(|(w, r)| w == LONG && r.top() > s.of("Description").expect("the title").1.center().y), "one long line in a sheet goes under its title whole: {:?}", s.texts);
}

#[test]
fn line_breaks_at_the_ends_leave_no_blank() {
    for on in BOTH {
        let plain = settled(on, 640.0, |ui, f| drop(f.info(ui, "Description", Show::Text("words")))).row.height();
        for v in ["words\n", "\nwords\n\n", "words\r\n"] {
            assert_eq!(settled(on, 640.0, |ui, f| drop(f.info(ui, "Description", Show::Text(v)))).row.height(), plain, "{on:?} {v:?}");
        }
        let none = settled(on, 640.0, |ui, f| drop(f.info(ui, "Description", Show::Text("\n\n"))));
        assert_eq!(none.row.height(), plain, "{on:?}: blank lines alone are no words");
    }
}

const TITLE: &str = "Ledger status";
const STATE: &str = "Never checked: no network set yet";

fn big(w: f32, title: &'static str, state: &'static str) -> (Seen, Rect) {
    let mut key = Rect::NOTHING;
    let s = settled(On::Page, w, |ui, f| {
        key = f.summary(ui, icons::Glyph::Queue, card::Tint::Blue, title, Some((Mark::Todo, state)), "4 entries", |ui| button::show(ui, button::Key::new("Put all on chain", button::Role::Secondary)).rect);
    });
    (s, key)
}

#[test]
fn a_big_cards_title_stays_when_its_state_does_not_fit() {
    let (s, key) = big(480.0, TITLE, STATE);
    let title = s.of(TITLE).unwrap_or_else(|| panic!("the title is whole; victim: one with the window at its narrowest who sees a state of nothing: {:?}", s.texts)).1;
    let (said, state) = s.of("Never").expect("the state is drawn").clone();
    assert!(said.ends_with('\u{2026}'), "the state is what is cut: {said}");
    assert!(state.left() > title.right() && state.right() <= key.left(), "between the title and the key: {title:?} {state:?} {key:?}");
    let (s, key) = big(380.0, "A title that is itself too long for the card", STATE);
    let title = s.of("A title").expect("the title keeps the room").clone();
    assert!(title.0.ends_with('\u{2026}') && title.1.right() <= key.left(), "{title:?} {key:?}");
}

#[test]
fn a_big_card_with_room_shows_its_title_and_state_whole() {
    let (s, key) = big(900.0, TITLE, STATE);
    let (title, state) = (s.of(TITLE).expect("the title").1, s.of(STATE).expect("the state").1);
    assert!(state.left() > title.right() && state.right() <= key.left(), "{title:?} {state:?} {key:?}");
}
