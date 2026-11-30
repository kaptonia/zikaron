use zikaron_ui::egui::{self, Pos2, Rect};
use zikaron_ui::palette::{c, C};
use zikaron_ui::{card, sheet};

const SCREEN: egui::Vec2 = egui::Vec2 { x: 1180.0, y: 800.0 };
const NOTE: &str = "请先查看变更";
const LONG: &str = "这一行说明写得很长很长,长到一格里放不下,要折成两行乃至三行,折了之后上下留白仍旧一样多,不偏上也不偏下。";

fn dressed() -> egui::Context {
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    ctx
}

fn run(ctx: &egui::Context, mut draw: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
    let mut out = None;
    for _ in 0..20 {
        let t = ctx.input(|i| i.time) + 0.1;
        let mut input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)), time: Some(t), ..Default::default() };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(2.0);
        out = Some(ctx.run_ui(input, |root| draw(root)));
    }
    out.expect("drawn")
}

fn flat(s: &egui::Shape, all: &mut Vec<egui::Shape>) {
    match s {
        egui::Shape::Vec(v) => v.iter().for_each(|x| flat(x, all)),
        x => all.push(x.clone()),
    }
}

struct Read {
    cell: (f32, f32),
    words: Rect,
    size: f32,
    colour: egui::Color32,
    lines: usize,
}

fn read(out: &egui::FullOutput, text: &str) -> Read {
    let mut all = Vec::new();
    out.shapes.iter().for_each(|cs| flat(&cs.shape, &mut all));
    let (words, size, colour, lines) = all
        .iter()
        .find_map(|s| match s {
            egui::Shape::Text(t) if t.galley.text() == text => {
                let f = &t.galley.job.sections[0].format;
                Some((t.galley.rect.translate(t.pos.to_vec2()), f.font_id.size, f.color, t.galley.rows.len()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("the note {text:?} is drawn"));
    let rule = c(C::Line2);
    let mut rules: Vec<f32> = all
        .iter()
        .filter_map(|s| match s {
            egui::Shape::LineSegment { points, stroke } if (points[0].y - points[1].y).abs() < 0.01 && stroke.color == rule => Some(points[0].y),
            _ => None,
        })
        .collect();
    rules.sort_by(f32::total_cmp);
    let above = rules.iter().copied().filter(|y| *y <= words.top()).last().expect("a rule above the note");
    let below = rules.iter().copied().find(|y| *y >= words.bottom()).expect("a rule below the note");
    Read { cell: (above, below), words, size, colour, lines }
}

fn rows(ui: &mut egui::Ui, text: &str) {
    card::form(ui, |ui, f| {
        f.row(ui, "详细信息", "", card::Value::Text("一"));
        f.note(ui, text);
        f.row(ui, "版本", "", card::Value::Text("二"));
    });
}

fn in_card(text: &str, width: f32) -> Read {
    let ctx = dressed();
    let out = run(&ctx, |root| {
        egui::CentralPanel::default().show_inside(root, |ui| {
            ui.allocate_ui(egui::vec2(width, 600.0), |ui| {
                ui.set_max_width(width);
                rows(ui, text);
            });
        });
    });
    read(&out, text)
}

fn in_sheet(text: &str) -> Read {
    let ctx = dressed();
    let out = run(&ctx, |root| {
        let mut n = 0;
        let _ = sheet::show(root.ctx(), sheet::Spec::new("note-row-sheet", 420.0), &mut n, |ui, _| rows(ui, text), |_, _| ());
    });
    read(&out, text)
}

fn sits_in_the_middle(name: &str, r: &Read) {
    let (above, below) = r.cell;
    let (over, under) = (r.words.top() - above, below - r.words.bottom());
    assert!((over - under).abs() < 0.6, "{name}: {over} over the words, {under} under them, in the cell {above}..{below}");
    assert_eq!(r.size, card::title_font().size, "{name}: the note is as large as a row's title");
    assert_eq!(r.colour, c(C::Ink2), "{name}: the note keeps its grey");
}

#[test]
fn a_note_sits_in_the_middle_of_its_cell_in_a_card_and_in_a_sheet_as_large_as_a_title_and_grey() {
    let card = in_card(NOTE, 720.0);
    assert_eq!(card.lines, 1);
    sits_in_the_middle("card", &card);
    let sheet = in_sheet(NOTE);
    assert_eq!(sheet.lines, 1);
    sits_in_the_middle("sheet", &sheet);
}

#[test]
fn a_note_that_wraps_keeps_as_much_room_over_it_as_under_it() {
    let long = in_card(LONG, 300.0);
    assert!(long.lines > 1, "the note wraps: {} lines", long.lines);
    sits_in_the_middle("wrapped", &long);
    let short = in_card(NOTE, 300.0);
    assert!(long.cell.1 - long.cell.0 > short.cell.1 - short.cell.0, "the wrapped note's cell grows with it");
}
