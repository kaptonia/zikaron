use crate::icons::{self, Glyph};
use crate::mark::{self, Mark};
use crate::motion::{self, Curve};
use crate::paint;
use crate::material::{self, Level};
use crate::palette::{c, C};
use crate::tokens::{self, Radius, Type};
use egui::{pos2, vec2, Rect};

pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    card_pad(ui, egui::vec2(tokens::CARD_PAD_X, tokens::CARD_PAD_Y), add)
}

fn block<R>(ui: &mut egui::Ui, pad: egui::Vec2, edge: f32, add: impl FnOnce(&mut egui::Ui) -> R, ground: impl FnOnce(Rect) -> Vec<egui::Shape>) -> (R, Rect) {
    let slot = ui.painter().add(egui::Shape::Noop);
    let id = ui.next_auto_id().with("zikaron-card");
    let (inner, shown) = crate::flow::grow(ui, id, |ui| {
        let r = egui::Frame::new().inner_margin(egui::Margin::symmetric((pad.x + edge) as i8, (pad.y + edge) as i8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            crate::sheet::framing(ui, add)
        });
        (r.inner, r.response.rect)
    });
    ui.painter().set(slot, egui::Shape::Vec(ground(shown)));
    (inner, shown)
}

pub fn card_pad<R>(ui: &mut egui::Ui, pad: egui::Vec2, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let bare = crate::sheet::inside(ui.ctx());
    block(ui, pad, 0.0, add, |r| if bare { Vec::new() } else { material::shapes(r, Radius::Card, Level::Card, 0.0) }).0
}

pub fn open_card<R>(ui: &mut egui::Ui, id: egui::Id, add: impl FnOnce(&mut egui::Ui) -> R) -> (R, egui::Response) {
    let slot = ui.painter().add(egui::Shape::Noop);
    let gid = ui.next_auto_id().with("zikaron-card");
    let (inner, rect) = crate::flow::grow(ui, gid, |ui| {
        let r = egui::Frame::new().inner_margin(egui::Margin::symmetric(tokens::CARD_PAD_X as i8, 16)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            crate::sheet::framing(ui, add)
        });
        (r.inner, r.response.rect)
    });
    let resp = ui.interact(rect, id, egui::Sense::click());
    let st = motion::states(ui.ctx(), id, resp.hovered(), resp.is_pointer_button_down_on(), resp.has_focus(), true);
    let press = 1.0 + (0.995 - 1.0) * st.press;
    let r = paint::scaled(rect, press);
    ui.painter().set(slot, egui::Shape::Vec(material::shapes(r, Radius::Card, Level::Card, st.lift())));
    crate::probe::row(ui.ctx(), rect);
    (inner, resp.on_hover_cursor(egui::CursorIcon::PointingHand))
}

pub fn choice<R>(ui: &mut egui::Ui, on: bool, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let (fill, line) = if on { (c(C::Sel), c(C::AccentWash)) } else { (c(C::Surface), c(C::Line)) };
    block(ui, vec2(14.0, 12.0), 1.0, add, |r| vec![egui::epaint::RectShape::new(r, Radius::Card.egui(), fill, egui::Stroke::new(1.0_f32, line), egui::StrokeKind::Inside).into()]).0
}

pub fn flat<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    block(ui, vec2(tokens::CARD_PAD_X, tokens::CARD_PAD_Y), 1.0, add, |r| vec![egui::epaint::RectShape::new(r, Radius::Card.egui(), c(C::Surface), egui::Stroke::new(1.0_f32, c(C::Line)), egui::StrokeKind::Inside).into()]).0
}

pub const BAR_H: f32 = 4.0;

pub fn bar(ui: &mut egui::Ui, frac: f32, w: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(w, BAR_H), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, BAR_H / 2.0, c(C::Line2));
    let mut done = r;
    done.set_width(r.width() * frac.clamp(0.0, 1.0));
    if done.width() > 0.0 {
        p.rect_filled(done, BAR_H / 2.0, c(C::Accent));
    }
    resp
}

pub const STATUS_GAP: f32 = 1.0;

fn status_line_h(ui: &egui::Ui, lead: Option<Mark>) -> f32 {
    let text = ui.ctx().fonts_mut(|f| f.row_height(&trail_font()));
    if lead.is_some() { text.max(tokens::MARK) } else { text }
}

pub fn status_size(ui: &egui::Ui, lead: Option<Mark>, line: &str, small: &str) -> egui::Vec2 {
    let mark_w = if lead.is_some() { tokens::MARK + ui.spacing().item_spacing.x } else { 0.0 };
    let line_w = crate::width::width_in(ui, line, trail_font()) + mark_w;
    if small.is_empty() {
        return vec2(line_w, status_line_h(ui, lead));
    }
    let small_w = crate::width::width_in(ui, small, Type::Small.font());
    vec2(line_w.max(small_w), status_line_h(ui, lead) + STATUS_GAP + Type::Small.line())
}

pub fn status(ui: &mut egui::Ui, lead: Option<Mark>, line: &str, small: &str) -> egui::Response {
    let size = status_size(ui, lead, line, small);
    let line_h = status_line_h(ui, lead);
    ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Max), |ui| {
        ui.spacing_mut().item_spacing.y = STATUS_GAP;
        let r = ui
            .allocate_ui_with_layout(vec2(size.x, line_h), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let turned = lead.and_then(|m| mark::turn(ui.ctx(), m));
                let r = ui.label(egui::RichText::new(line).font(trail_font()).color(c(C::Ink).gamma_multiply(mark::come(turned))));
                if let Some(m) = lead {
                    let (at, _) = ui.allocate_exact_size(vec2(tokens::MARK, tokens::MARK), egui::Sense::hover());
                    mark::paint_turn(ui.ctx(), ui.painter(), at.center(), m, tokens::MARK, turned);
                }
                r
            })
            .inner;
        if !small.is_empty() {
            ui.label(egui::RichText::new(small).font(Type::Small.font()).color(c(C::Ink2)).line_height(Some(Type::Small.line())));
        }
        r
    })
    .inner
}

pub fn card_title(ui: &mut egui::Ui, s: &str) {
    paint::text(ui, s, Type::Card, c(C::Ink));
}

pub fn flat_title(ui: &mut egui::Ui, s: &str) {
    ui.label(egui::RichText::new(s).font(egui::FontId::new(Type::Small.size(), crate::fonts::strong())).color(c(C::Ink)).line_height(Some(Type::Note.line())));
}

pub fn group_title(ui: &mut egui::Ui, s: &str) {
    indented(ui, paint::wrapped(ui, s, egui::FontId::new(Type::Small.size(), crate::fonts::strong()), c(C::Ink2), Type::Small.line(), ui.available_width() - lead(ui)));
    ui.add_space((8.0 - ui.spacing().item_spacing.y).max(0.0));
}

pub fn group_head<R>(ui: &mut egui::Ui, s: &str, trail: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let (_, r) = crate::width::then_at(ui, tokens::KEY_H, trail, |ui, room| {
        indented(ui, paint::wrapped(ui, s, egui::FontId::new(Type::Small.size(), crate::fonts::strong()), c(C::Ink2), Type::Small.line(), room - lead(ui)));
    });
    ui.add_space((8.0 - ui.spacing().item_spacing.y).max(0.0));
    r
}

pub fn chain_head<R>(ui: &mut egui::Ui, name: &str, sub: &str, pills: &[(&str, crate::palette::Tone)], trail: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let (_, r) = crate::width::then_at(ui, tokens::KEY_H, trail, |ui, room| {
        ui.spacing_mut().item_spacing.x = tokens::S2;
        let from = lead(ui);
        ui.add_space(from);
        let words = paint::galley(ui, name, Type::Body, c(C::Ink));
        let lead_w = words.size().x.min((room - from).max(0.0));
        let (at, _) = ui.allocate_exact_size(vec2(lead_w, Type::Body.line()), egui::Sense::hover());
        let p = ui.painter().clone();
        let _ = paint::at(&p, ui, at.left_center(), egui::Align2::LEFT_CENTER, name, Type::Body, c(C::Ink), lead_w);
        if !sub.is_empty() {
            let _ = ui.label(egui::RichText::new(sub).font(Type::Small.font()).color(c(C::Ink2)));
        }
        for (p, tone) in pills {
            let _ = mark::pill(ui, p, *tone);
        }
    });
    ui.add_space((8.0 - ui.spacing().item_spacing.y).max(0.0));
    r
}

pub fn group_foot(ui: &mut egui::Ui, s: &str) {
    ui.add_space((10.0 - ui.spacing().item_spacing.y).max(0.0));
    indented(ui, paint::wrapped(ui, s, Type::Small.font(), c(C::Ink2), Type::Small.line(), ui.available_width() - lead(ui)));
}

fn lead(ui: &egui::Ui) -> f32 {
    if crate::sheet::inside(ui.ctx()) { 0.0 } else { 4.0 }
}

fn indented(ui: &mut egui::Ui, words: std::sync::Arc<egui::Galley>) {
    let from = lead(ui);
    let size = vec2(from + words.size().x, words.size().y);
    crate::width::cell(ui, size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.add_space(from);
        ui.add(egui::Label::new(words));
    });
}

pub fn section<R>(ui: &mut egui::Ui, title: &str, foot: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        if !title.is_empty() {
            group_title(ui, title);
        }
        let r = add(ui);
        if !foot.is_empty() {
            group_foot(ui, foot);
        }
        r
    })
    .inner
}

pub struct Tile<'a> {
    pub title: &'a str,
    pub figure: &'a str,
    pub mark: Option<Mark>,
    pub figure_colour: Option<egui::Color32>,
    pub sub: &'a str,
    pub mono_figure: bool,
    pub clickable: bool,
}

pub fn tile(ui: &mut egui::Ui, t: &Tile) -> egui::Response {
    let w = ui.available_width();
    let h_target = crate::grid::cell_height(ui).max(0.0);
    let pad = vec2(18.0, 16.0);
    let fig_font = if t.mono_figure { egui::FontId::new(16.0, egui::FontFamily::Monospace) } else { Type::Figure.font() };
    let content_h = Type::Note.line() + 6.0 + Type::Figure.line() + if t.sub.is_empty() { 0.0 } else { 2.0 + Type::Small.line() };
    let h = (content_h + pad.y * 2.0).max(h_target);
    let sense = if t.clickable { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), sense);
    let id = resp.id;
    let hot = motion::states(ui.ctx(), id, resp.hovered(), resp.is_pointer_button_down_on(), resp.has_focus(), t.clickable).hover;
    let press = motion::to(ui.ctx(), id.with("press"), if t.clickable && resp.is_pointer_button_down_on() { 0.99 } else { 1.0 }, tokens::FAST, Curve::Ease);
    let r = paint::scaled(rect.translate(vec2(0.0, -hot)), press);
    let p = ui.painter();
    material::paint(p, r, Radius::Card, Level::Card, hot);
    let inner = r.shrink2(pad);
    let room = inner.width();
    let title_fit = crate::width::elide_to(ui, t.title, Type::Note.font(), room);
    p.text(inner.left_top(), egui::Align2::LEFT_TOP, &title_fit, Type::Note.font(), c(C::Ink2));
    let fy = inner.top() + Type::Note.line() + 6.0;
    let mut x = inner.left();
    if let Some(m) = t.mark {
        mark::paint_mark(ui.ctx(), p, pos2(x + 9.0, fy + Type::Figure.line() / 2.0), m, tokens::MARK);
        x += 18.0 + 8.0;
    }
    let colour = t.figure_colour.unwrap_or(c(C::Ink));
    let fit = crate::width::elide_to(ui, t.figure, fig_font.clone(), (inner.right() - x).max(0.0));
    let line = Rect::from_min_max(pos2(x, fy), pos2(inner.right(), fy + Type::Figure.line()));
    paint::rolling(ui, id.with("figure"), line, &fit, fig_font, colour);
    if !t.sub.is_empty() {
        let sy = fy + Type::Figure.line() + 2.0;
        let fit = crate::width::elide_to(ui, t.sub, Type::Small.font(), room);
        p.text(pos2(inner.left(), sy), egui::Align2::LEFT_TOP, fit, Type::Small.font(), c(C::Ink3));
    }
    crate::probe::tile(ui.ctx(), rect, title_fit == t.title);
    if t.clickable {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

pub fn grid3<R>(ui: &mut egui::Ui, id_salt: &str, n: usize, cell: impl FnMut(&mut egui::Ui, usize) -> R) -> Vec<R> {
    grid(ui, id_salt, n, tokens::GRID3_MIN_W, cell)
}

pub fn grid2<R>(ui: &mut egui::Ui, id_salt: &str, n: usize, cell: impl FnMut(&mut egui::Ui, usize) -> R) -> Vec<R> {
    grid(ui, id_salt, n, tokens::GRID2_MIN_W, cell)
}

pub fn grid<R>(ui: &mut egui::Ui, id_salt: &str, n: usize, min_w: f32, cell: impl FnMut(&mut egui::Ui, usize) -> R) -> Vec<R> {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(tokens::CARD_GAP, tokens::CARD_GAP);
        crate::grid::tiles_min(ui, id_salt, n, min_w, cell)
    })
    .inner
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Main,
    Side,
}

pub fn two_cols(ui: &mut egui::Ui, side_w: f32, min_main: f32, draw: impl FnMut(&mut egui::Ui, Side)) {
    cols(ui, false, side_w, min_main, draw);
}

pub fn form_and_result(ui: &mut egui::Ui, form_w: f32, min_rest: f32, draw: impl FnMut(&mut egui::Ui, Side)) {
    cols(ui, true, form_w, min_rest, draw);
}

fn cols(ui: &mut egui::Ui, fixed_left: bool, fixed_w: f32, min_rest: f32, mut draw: impl FnMut(&mut egui::Ui, Side)) {
    let w = ui.available_width();
    let gap = tokens::CARD_GAP;
    let side_w = fixed_w;
    let min_main = min_rest;
    if w < min_main + gap + side_w {
        ui.vertical(|ui| {
            ui.set_width(w);
            ui.spacing_mut().item_spacing.y = tokens::CARD_GAP;
            draw(ui, Side::Main);
            draw(ui, Side::Side);
        });
        return;
    }
    let lw = if fixed_left { side_w } else { w - side_w - gap };
    let side_w = if fixed_left { w - lw - gap } else { side_w };
    let top = ui.cursor().min;
    let l = ui
        .scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_size(top, vec2(lw, f32::INFINITY))), |ui| {
            ui.set_width(lw);
            ui.spacing_mut().item_spacing.y = tokens::CARD_GAP;
            draw(ui, Side::Main);
        })
        .response
        .rect;
    let r = ui
        .scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(top.x + lw + gap, top.y), vec2(side_w, f32::INFINITY))), |ui| {
            ui.set_width(side_w);
            ui.spacing_mut().item_spacing.y = tokens::CARD_GAP;
            draw(ui, Side::Side);
        })
        .response
        .rect;
    let bottom = l.bottom().max(r.bottom());
    ui.allocate_rect(Rect::from_min_max(top, pos2(top.x + w, bottom)), egui::Sense::hover());
}

pub fn form<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui, &mut Form) -> R) -> R {
    let card_slot = ui.painter().add(egui::Shape::Noop);
    let fill_slot = ui.painter().add(egui::Shape::Noop);
    let top = ui.cursor().min;
    let w = ui.available_width();
    let gid = ui.next_auto_id().with("zikaron-form");
    let label_w = ui.ctx().data(|d| d.get_temp::<f32>(gid.with("label"))).unwrap_or(0.0);
    let sheet = crate::sheet::inside(ui.ctx());
    let mut f = Form {
        rows: 0,
        width: w,
        bottom: top.y,
        fills: Vec::new(),
        lights: Vec::new(),
        lines: Vec::new(),
        id: gid,
        label_w,
        label_max: 0.0,
        top,
        group: None,
        open_row: None,
        next_key: None,
        item: None,
        quiet: false,
        sheet,
        next_tag: None,
        next_trail_h: None,
        tail: 0.0,
        fold_last: false,
        corner: if sheet { ui.ctx().data(|d| d.get_temp::<f32>(crate::sheet::rows_corner_id())).unwrap_or(Radius::Card.px()) } else { Radius::Card.px() },
    };
    let (r, shown) = crate::flow::grow(ui, gid, |ui| {
        let r = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                crate::sheet::framing(ui, |ui| add(ui, &mut f))
            })
            .inner;
        let bottom = f.bottom;
        f.close_row(ui, bottom);
        if f.sheet && f.fold_last {
            let at = (f.bottom, f.tail);
            ui.ctx().data_mut(|d| d.insert_temp(crate::sheet::trailing(), at));
        }
        if let Some(g) = f.group.take() {
            let _ = g.finish(ui.ctx());
        }
        (r, Rect::from_min_size(top, vec2(w, (f.bottom - top.y).max(0.0))))
    });
    let rect = Rect::from_min_size(top, vec2(w, shown.height()));
    if f.label_max != f.label_w {
        ui.ctx().data_mut(|d| d.insert_temp(gid.with("label"), f.label_max));
        ui.ctx().request_discard("a card's label column changed");
    }
    crate::probe::boxed(ui.ctx(), ui.layer_id(), rect);
    if !sheet {
        ui.painter().set(card_slot, egui::Shape::Vec(material::shapes(rect, Radius::Card, Level::Card, 0.0)));
    }
    let fills: Vec<egui::Shape> = f
        .fills
        .iter()
        .map(|(r, col)| {
            let (b, round) = f.band_of(rect, *r);
            let (slot, card) = f.bounds_of(rect, *r);
            crate::probe::lit(ui.ctx(), crate::probe::Lit { block: b, corners: round, slot, card, card_corner: f.corner });
            egui::epaint::RectShape::filled(b, round, *col).into()
        })
        .chain(f.lights.iter().filter_map(|(r, at, col)| {
            let (b, round) = f.band_of(rect, *r);
            material::glow_shape_corners(b, round, *at, *col)
        }))
        .collect();
    ui.painter().set(fill_slot, egui::Shape::Vec(fills));
    r
}

const GLYPH_LEAD: f32 = 28.0 + 16.0;
const ROW_H: f32 = 56.0;
const SHEET_ROW_H: f32 = 48.0;
const TITLE_LINE: f32 = 21.0;
const SUB_GAP: f32 = 1.0;
const KEY_MIN_W: f32 = 92.0;
const TRAIL_GAP: f32 = 8.0;
const TRAIL_FLOOR: f32 = 96.0;
const WORDS_GAP: f32 = 16.0;
const COPY_SIZE: f32 = 15.0;

pub fn title_font() -> egui::FontId {
    egui::FontId::new(15.0, crate::fonts::medium())
}

fn trail_font() -> egui::FontId {
    egui::FontId::new(14.0, egui::FontFamily::Proportional)
}

#[derive(Clone, Copy, Debug)]
pub struct SettingWords<'a> {
    pub save: &'a str,
    pub saved: &'a str,
    pub unit: &'a str,
    pub hint: &'a str,
    pub key_w: f32,
}

pub struct Form {
    rows: usize,
    width: f32,
    bottom: f32,
    fills: Vec<(Rect, egui::Color32)>,
    lights: Vec<(Rect, egui::Pos2, egui::Color32)>,
    lines: Vec<f32>,
    id: egui::Id,
    label_w: f32,
    label_max: f32,
    top: egui::Pos2,
    group: Option<crate::flow::Group>,
    open_row: Option<(u64, f32, usize)>,
    next_key: Option<u64>,
    item: Option<u64>,
    quiet: bool,
    sheet: bool,
    corner: f32,
    next_tag: Option<(String, bool)>,
    next_trail_h: Option<f32>,
    tail: f32,
    fold_last: bool,
}

#[derive(Clone, Copy, Debug)]
pub enum Show<'a> {
    Text(&'a str),
    Mono(&'a str),
    Copy(&'a str),
    Short(&'a str),
    CopyAs(&'a str, &'a str),
    Empty(&'a str),
    Mark(Mark, &'a str),
    MarkAmount(Mark, &'a crate::layer::Amount),
    Pill(&'a str, crate::palette::Tone),
}

pub enum Value<'a> {
    None,
    Text(&'a str),
    Mono(&'a str),
    Nav,
    NavWith(&'a str),
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Ok,
    Blue,
    Warn,
    Bad,
}

#[derive(Clone, Copy, Debug)]
pub enum Fact<'a> {
    Text(&'a str),
    Mono(&'a str),
    Warn(&'a str),
    Quiet(&'a str),
    Amount(&'a crate::layer::Amount),
}

#[derive(Clone, Debug)]
pub enum Detail {
    Mono(String),
    Figure(String),
    Text(String),
    Quiet(String),
}

pub fn file_name(ui: &mut egui::Ui, name: &str, note: &str, whole: &str, room: f32) -> egui::Response {
    let note_w = if note.is_empty() { 0.0 } else { crate::paint::galley(ui, note, Type::Small, c(C::Ink3)).size().x + ui.spacing().item_spacing.x };
    if !note.is_empty() {
        let _ = crate::paint::line(ui, note, Type::Small, c(C::Ink3), room);
    }
    let r = crate::paint::line(ui, name, Type::Note, c(C::Ink), (room - note_w).max(0.0));
    crate::layer::tip(r, whole)
}

pub fn short(v: &str) -> String {
    let n = v.chars().count();
    if n <= 13 {
        return v.to_string();
    }
    let head: String = v.chars().take(6).collect();
    let tail: String = v.chars().skip(n - 4).collect();
    format!("{head}\u{2026}{tail}")
}

const TAG_GAP: f32 = 10.0;

fn tag_font() -> egui::FontId {
    egui::FontId::new(Type::Micro.size(), crate::fonts::medium())
}

const QUIET_GAP: f32 = 8.0;

fn title_tag_w(ui: &egui::Ui, s: &str, quiet: bool) -> f32 {
    if quiet {
        return QUIET_GAP + ui.painter().layout_no_wrap(s.to_string(), Type::Small.font(), c(C::Ink3)).size().x;
    }
    TAG_GAP + ui.painter().layout_no_wrap(s.to_string(), tag_font(), c(C::AccentInk)).size().x + 20.0
}

fn title_tag(ui: &egui::Ui, at: egui::Pos2, s: &str, quiet: bool) {
    let p = ui.painter();
    if quiet {
        p.text(pos2(at.x + QUIET_GAP, at.y), egui::Align2::LEFT_CENTER, s, Type::Small.font(), c(C::Ink3));
        return;
    }
    let g = p.layout_no_wrap(s.to_string(), tag_font(), c(C::AccentInk));
    let r = Rect::from_min_size(pos2(at.x + TAG_GAP, at.y - 10.0), vec2(g.size().x + 20.0, 20.0));
    p.rect_filled(r, egui::CornerRadius::same(10), c(C::AccentWash));
    p.galley(pos2(r.left() + 10.0, r.center().y - g.size().y / 2.0), g, c(C::AccentInk));
}

fn text_h(ui: &egui::Ui, s: &str, font: egui::FontId, one: f32) -> f32 {
    if !s.contains('\n') {
        return one;
    }
    ui.painter().layout_no_wrap(s.to_string(), font, c(C::Ink)).size().y.max(one)
}

fn each_line(s: &str, fit: impl Fn(&str) -> String) -> String {
    s.split('\n').map(fit).collect::<Vec<_>>().join("\n")
}

fn no_blank_ends(s: &str) -> &str {
    if s.contains('\n') { s.trim_end().trim_start_matches(['\n', '\r']) } else { s }
}

fn sub_font(mono: bool) -> egui::FontId {
    if mono { Type::MonoSub.font() } else { Type::Small.font() }
}

#[derive(Clone, Copy)]
struct WordsH {
    title: f32,
    sub: f32,
}

impl WordsH {
    fn of(ui: &egui::Ui, title: &str, sub: &str, sub_mono: bool) -> WordsH {
        WordsH { title: text_h(ui, title, title_font(), TITLE_LINE), sub: if sub.is_empty() { 0.0 } else { SUB_GAP + text_h(ui, sub, sub_font(sub_mono), Type::Small.line()) } }
    }

    fn all(self) -> f32 {
        self.title + self.sub
    }
}

fn drawn_text_h(ui: &egui::Ui, start: usize) -> Option<f32> {
    fn reach(s: &egui::Shape, all: &mut egui::Rangef) {
        match s {
            egui::Shape::Text(t) if !t.galley.job.text.is_empty() => {
                all.min = all.min.min(t.pos.y + t.galley.rect.top());
                all.max = all.max.max(t.pos.y + t.galley.rect.bottom());
            }
            egui::Shape::Vec(v) => v.iter().for_each(|x| reach(x, all)),
            _ => {}
        }
    }
    let mut all = egui::Rangef::NOTHING;
    ui.ctx().graphics(|g| {
        if let Some(l) = g.get(ui.layer_id()) {
            l.all_entries().skip(start).filter(|cs| cs.clip_rect == ui.clip_rect()).for_each(|cs| reach(&cs.shape, &mut all));
        }
    });
    (all.max > all.min).then(|| all.span())
}

#[derive(Clone, Copy, Default)]
struct SheetRows {
    pass: u64,
    tallest: f32,
    kept: f32,
}

impl SheetRows {
    fn of(ui: &egui::Ui, own: f32) -> f32 {
        let ctx = ui.ctx();
        let pass = ctx.cumulative_pass_nr();
        let id = egui::Id::new("zikaron-sheet-lit-rows").with(ui.layer_id());
        let mut s = ctx.data(|d| d.get_temp::<SheetRows>(id)).unwrap_or_default();
        if s.pass != pass {
            s = SheetRows { pass, tallest: 0.0, kept: if s.pass + 1 == pass { s.tallest } else { 0.0 } };
        }
        if s.tallest > 0.0 && own > s.kept.max(s.tallest) + 0.5 {
            ctx.request_discard("a sheet's pressable rows are one height");
        }
        s.tallest = s.tallest.max(own);
        ctx.data_mut(|d| d.insert_temp(id, s));
        s.kept.max(s.tallest)
    }
}

impl Form {
    fn pad_x(&self) -> f32 {
        if self.sheet {
            0.0
        } else {
            tokens::FORM_PAD_X
        }
    }

    fn value_room(&self, ui: &egui::Ui, title: &str, lead: f32) -> f32 {
        let title_w = ui.painter().layout_no_wrap(title.to_string(), title_font(), c(C::Ink)).size().x;
        (self.width - 2.0 * self.pad_x() - lead - title_w - 2.0 * TRAIL_GAP).max(40.0)
    }

    fn rule(&mut self, ui: &mut egui::Ui, top: f32) {
        self.begin(ui, top);
        let quiet = std::mem::take(&mut self.quiet);
        if self.rows > 0 && !quiet {
            let left = ui.max_rect().left();
            ui.painter().hline((left + self.pad_x())..=(left + self.width - self.pad_x()), top, egui::Stroke::new(1.0_f32, c(C::Line2)));
            self.lines.push(top);
        }
        self.rows += 1;
    }

    fn begin(&mut self, ui: &egui::Ui, top: f32) {
        self.close_row(ui, top);
        self.tail = 0.0;
        self.fold_last = false;
        self.item = self.next_key.take();
        if let Some(g) = &self.group {
            let k = self.item.unwrap_or_else(|| egui::Id::new(("zikaron-form-row", self.rows)).value());
            self.open_row = Some((k, top, g.start(ui.ctx())));
        }
    }

    fn close_row(&mut self, ui: &egui::Ui, bottom: f32) {
        if let (Some(g), Some((k, top, start))) = (self.group.as_mut(), self.open_row.take()) {
            let rect = Rect::from_min_max(pos2(self.top.x, top), pos2(self.top.x + self.width, bottom.max(top)));
            g.row(ui.ctx(), k, rect, start);
        }
    }

    pub fn keep(&mut self, ui: &egui::Ui) {
        if self.group.is_none() && self.rows == 0 {
            self.group = Some(crate::flow::Group::new(ui, self.id.with("keep"), self.top, self.width));
        }
    }

    fn known<R>(&self, ctx: &egui::Context, part: &str, draw: impl FnOnce() -> R) -> R {
        match self.item {
            Some(k) => mark::item(ctx, (k, part), draw),
            None => draw(),
        }
    }

    pub fn key(&mut self, k: impl std::hash::Hash) {
        self.next_key = Some(egui::Id::new(k).value());
    }

    fn lit(&mut self, ui: &egui::Ui, id: egui::Id, rect: Rect, resp: &egui::Response, open: bool) -> f32 {
        let on = open && crate::flow::pointer_on(ui, rect);
        if open && on && resp.is_pointer_button_down_on() {
            self.fills.push((rect, c(C::Press)));
        } else if on {
            self.fills.push((rect, c(C::Hover)));
        }
        let (glow, at) = material::glow_at(ui, id, rect, on);
        if glow > 0.0 {
            self.lights.push((rect, at, c(C::Accent).gamma_multiply(0.04 * glow)));
        }
        if on { 1.0 } else { 0.0 }
    }

    fn band_of(&self, card: Rect, slot: Rect) -> (Rect, egui::CornerRadius) {
        use crate::band::Bound;
        let (slot, _) = self.bounds_of(card, slot);
        let at = |y: f32| if !self.sheet && self.lines.iter().any(|l| (l - y).abs() < 0.5) && (y - card.top()).abs() >= 0.5 && (y - card.bottom()).abs() >= 0.5 { Bound::Line } else { Bound::Edge };
        crate::band::block(slot, self.corner, at(slot.top()), at(slot.bottom()))
    }

    fn bounds_of(&self, card: Rect, slot: Rect) -> (Rect, Rect) {
        let across = if self.sheet { tokens::SHEET_PAD } else { 0.0 };
        let wide = |r: Rect| Rect::from_min_max(pos2(r.left() - across, r.top()), pos2(r.right() + across, r.bottom()));
        (wide(slot), wide(card))
    }

    fn place(&mut self, ui: &mut egui::Ui, h: f32, sense: egui::Sense) -> (Rect, egui::Response) {
        let top = ui.cursor().min.y;
        self.rule(ui, top);
        let rect = Rect::from_min_size(pos2(ui.max_rect().left(), top), vec2(self.width, h));
        let resp = ui.allocate_rect(rect, sense);
        crate::probe::part(ui.ctx(), ui.layer_id(), rect);
        self.bottom = rect.bottom();
        (rect, resp)
    }

    pub fn trail_height(&mut self, h: f32) {
        self.next_trail_h = Some(h);
    }

    fn pad_y(&self) -> f32 {
        if self.sheet { 8.0 } else { 10.0 }
    }

    fn height(&self, words: f32) -> f32 {
        let least = if self.sheet { SHEET_ROW_H } else { ROW_H };
        (words.max(self.next_trail_h.unwrap_or(0.0)) + self.pad_y() * 2.0).max(least)
    }

    fn lit_height(&self, ui: &egui::Ui, words: f32) -> f32 {
        let own = self.height(words);
        if self.sheet { SheetRows::of(ui, own) } else { own }
    }

    #[allow(clippy::too_many_arguments)]
    fn words(ui: &egui::Ui, rect: Rect, x: f32, title: &str, sub: &str, sub_mono: bool, room: f32, ink: egui::Color32, tag: Option<(&str, bool)>) {
        let title = if crate::sheet::echoes_title(ui.ctx(), title) { "" } else { title };
        let p = ui.painter();
        let font = title_font();
        let tag_w = tag.map(|(s, quiet)| title_tag_w(ui, s, quiet)).unwrap_or(0.0);
        let h = WordsH::of(ui, title, sub, sub_mono);
        let ty = rect.center().y - h.all() / 2.0;
        let fit = each_line(title, |l| crate::width::elide_to(ui, l, font.clone(), (room - tag_w).max(0.0)));
        let tr = p.text(pos2(x, ty + h.title / 2.0), egui::Align2::LEFT_CENTER, fit, font, ink);
        if let Some((s, quiet)) = tag {
            title_tag(ui, pos2(tr.right(), ty + h.title / 2.0), s, quiet);
        }
        if sub.is_empty() {
            return;
        }
        let sy = ty + h.title + (SUB_GAP + h.sub) / 2.0;
        let sfont = sub_font(sub_mono);
        let sfit = each_line(sub, |l| if sub_mono { crate::width::elide_mid(ui, l, sfont.clone(), room) } else { crate::width::elide_to(ui, l, sfont.clone(), room) });
        p.text(pos2(x, sy), egui::Align2::LEFT_CENTER, sfit, sfont, c(C::Ink2));
    }

    fn title_share(ui: &egui::Ui, title: &str, sub: &str, sub_mono: bool, tag: Option<&(String, bool)>, room: f32) -> f32 {
        let title = if crate::sheet::echoes_title(ui.ctx(), title) { "" } else { title };
        if title.is_empty() && sub.is_empty() {
            return 0.0;
        }
        let tag_w = tag.map(|(s, quiet)| title_tag_w(ui, s, *quiet)).unwrap_or(0.0);
        let sfont = sub_font(sub_mono);
        let want = (crate::width::width_in(ui, title, title_font()) + tag_w).max(if sub.is_empty() { 0.0 } else { crate::width::width_in(ui, sub, sfont) });
        (want + WORDS_GAP).min((room - TRAIL_FLOOR).max(0.0))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn line<R>(&mut self, ui: &mut egui::Ui, lead: Option<Lead>, title: &str, sub: &str, sub_mono: bool, nav: bool, ink: egui::Color32, trail: impl FnOnce(&mut egui::Ui) -> R) -> (egui::Response, R) {
        self.line_as(ui, lead, title, sub, sub_mono, nav, nav, ink, trail)
    }

    pub fn choice<R>(&mut self, ui: &mut egui::Ui, open: bool, chosen: bool, words: impl FnOnce(&mut egui::Ui), trail: impl FnOnce(&mut egui::Ui) -> R) -> (egui::Response, R) {
        let ink = if open { c(C::Ink) } else { c(C::Ink3) };
        self.line_as(ui, None, "", "", false, open, false, ink, |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(COPY_SIZE, COPY_SIZE), egui::Sense::hover());
            if chosen {
                icons::glyph_at(ui.painter(), Glyph::Check, r.center(), COPY_SIZE, c(C::Accent));
            }
            let r = trail(ui);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), words);
            r
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn line_as<R>(&mut self, ui: &mut egui::Ui, lead: Option<Lead>, title: &str, sub: &str, sub_mono: bool, open: bool, nav: bool, ink: egui::Color32, trail: impl FnOnce(&mut egui::Ui) -> R) -> (egui::Response, R) {
        let words_h = WordsH::of(ui, title, sub, sub_mono).all();
        let told = self.height(words_h);
        let tall_id = ui.next_auto_id().with("zikaron-row-trail-text");
        let kept = ui.data(|d| d.get_temp::<f32>(tall_id)).unwrap_or(0.0);
        self.next_trail_h = Some(self.next_trail_h.unwrap_or(0.0).max(kept));
        let h = if open { self.lit_height(ui, words_h) } else { self.height(words_h) };
        self.next_trail_h = None;
        let (rect, resp) = self.place(ui, h, if open { egui::Sense::click() } else { egui::Sense::hover() });
        let hot = self.lit(ui, resp.id, rect, &resp, open);
        let x0 = rect.left() + self.pad_x();
        let right = rect.right() - self.pad_x();
        let p = ui.painter().clone();
        let mut x = x0;
        match lead {
            Some(Lead::Glyph(g)) => {
                icons::glyph_at(&p, g, pos2(x + 14.0, rect.center().y), 18.0, crate::palette::mix(c(C::Ink2), c(C::Ink), hot));
                x += GLYPH_LEAD;
            }
            Some(Lead::Mark(m)) => {
                self.known(ui.ctx(), "lead", || mark::paint_mark(ui.ctx(), &p, pos2(x + 9.0, rect.center().y), m, tokens::MARK));
                x += 18.0 + 12.0;
            }
            None => {}
        }
        let mut rx = right;
        if nav {
            icons::glyph_at(&p, Glyph::Chev, pos2(rx - 7.5, rect.center().y), COPY_SIZE, c(C::Ink3));
            rx -= COPY_SIZE + TRAIL_GAP;
        }
        let ctl = Rect::from_min_max(pos2((x + Self::title_share(ui, title, sub, sub_mono, self.next_tag.as_ref(), rx - x)).min(rx), rect.top()), pos2(rx, rect.bottom()));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(ctl).layout(egui::Layout::right_to_left(egui::Align::Center)));
        child.spacing_mut().item_spacing.x = TRAIL_GAP;
        if open {
            child.style_mut().interaction.selectable_labels = false;
        }
        let start = crate::flow::mark(ui.ctx(), ui.layer_id());
        let r = self.known(ui.ctx(), "trail", || trail(&mut child));
        let used = child.min_rect();
        let text = if ui.is_rect_visible(rect) { drawn_text_h(ui, start).unwrap_or(0.0) } else { kept };
        let tall = if text + self.pad_y() * 2.0 > told + 0.5 { text } else { 0.0 };
        if (tall - kept).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(tall_id, tall));
            ui.ctx().request_discard("a row is as tall as the text drawn in it");
            if !ui.ctx().will_discard() {
                ui.ctx().request_repaint();
            }
        }
        self.tail = if open { 0.0 } else { ((rect.height() - words_h.max(used.height())) / 2.0).max(0.0) };
        let title_room = ((if used.width() > 1.0 { used.left() - 16.0 } else { rx }) - x).max(0.0);
        let tag = self.next_tag.take();
        Self::words(ui, rect, x, title, sub, sub_mono, title_room, ink, tag.as_ref().map(|(s, q)| (s.as_str(), *q)));
        let resp = if open && !nav { ui.interact(rect, resp.id.with("choose"), egui::Sense::click()) } else { resp };
        let resp = if open { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
        (resp, r)
    }

    pub fn row(&mut self, ui: &mut egui::Ui, title: &str, note: &str, value: Value) -> egui::Response {
        self.row_with(ui, None, title, note, value, |_| {})
    }

    pub fn row_with(&mut self, ui: &mut egui::Ui, lead: Option<Mark>, title: &str, note: &str, value: Value, right: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let nav = matches!(value, Value::Nav | Value::NavWith(_));
        let off = matches!(value, Value::Off);
        let ink = if off { c(C::Ink3) } else { c(C::Ink) };
        let (resp, _) = self.line(ui, lead.map(Lead::Mark), title, note, false, nav, ink, |ui| {
            match value {
                Value::NavWith(s) | Value::Text(s) => {
                    ui.label(egui::RichText::new(s).font(trail_font()).color(c(C::Ink2)));
                }
                Value::Mono(s) => {
                    ui.label(egui::RichText::new(s).font(Type::MonoSmall.font()).color(c(C::Ink)));
                }
                Value::Off => {
                    let (r, _) = ui.allocate_exact_size(vec2(COPY_SIZE, COPY_SIZE), egui::Sense::hover());
                    icons::glyph_at(ui.painter(), Glyph::Chev, r.center(), COPY_SIZE, c(C::Ink3).gamma_multiply(tokens::OFF));
                }
                Value::None | Value::Nav => {}
            }
            right(ui);
        });
        resp
    }

    pub fn info(&mut self, ui: &mut egui::Ui, title: &str, show: Show) -> Option<String> {
        let show = match show {
            Show::Text(v) => Show::Text(no_blank_ends(v)),
            Show::Empty(v) => Show::Empty(no_blank_ends(v)),
            Show::Mark(m, v) => Show::Mark(m, no_blank_ends(v)),
            show => show,
        };
        if title.trim().is_empty() || crate::sheet::echoes_title(ui.ctx(), title) {
            match show {
                Show::Text(v) => return self.alone(ui, v, c(C::Ink)),
                Show::Empty(v) => return self.alone(ui, v, c(C::Ink3)),
                _ => {}
            }
        }
        if matches!(show, Show::Empty(v) | Show::Text(v) if v.is_empty()) {
            return self.alone(ui, title, c(C::Ink));
        }
        let room = self.value_room(ui, title, 0.0);
        let (words, mark, ink) = match show {
            Show::Text(v) => (v, None, c(C::Ink2)),
            Show::Empty(v) => (v, None, c(C::Ink3)),
            Show::Mark(m, v) => (v, Some(m), c(C::Ink2)),
            Show::MarkAmount(m, a) => (a.shown.as_str(), Some(m), c(C::Ink2)),
            _ => ("", None, c(C::Ink2)),
        };
        let beside = if mark.is_some() { room - tokens::MARK - TRAIL_GAP } else { room };
        if !words.is_empty() && (words.contains('\n') || (self.sheet && !self.words_fit(ui, words, beside))) {
            return self.words_under(ui, title, words, mark, ink);
        }
        self.line(ui, None, title, "", false, false, c(C::Ink), |ui| show_value(ui, show, room)).1
    }

    fn alone(&mut self, ui: &mut egui::Ui, words: &str, ink: egui::Color32) -> Option<String> {
        let room = (self.width - self.pad_x() * 2.0).max(40.0);
        if !words.contains('\n') && (!self.sheet || crate::width::width_in(ui, words, title_font()) <= room) {
            return self.line(ui, None, words, "", false, false, ink, |_| None).1;
        }
        let g = crate::paint::wrapped(ui, words, title_font(), ink, TITLE_LINE, room);
        let body = g.size().y;
        let (rect, resp) = self.place(ui, self.height(body), egui::Sense::hover());
        let _ = self.lit(ui, resp.id, rect, &resp, false);
        self.next_trail_h = None;
        let top = rect.top() + (rect.height() - body) / 2.0;
        ui.painter().galley(pos2(rect.left() + self.pad_x(), top), g, ink);
        self.tail = 0.0;
        None
    }

    fn words_fit(&self, ui: &egui::Ui, words: &str, room: f32) -> bool {
        crate::width::width_in(ui, words, trail_font()) <= room
    }

    fn words_under(&mut self, ui: &mut egui::Ui, title: &str, words: &str, mark: Option<Mark>, ink: egui::Color32) -> Option<String> {
        let w = (self.width - self.pad_x() * 2.0).max(40.0);
        let g = crate::paint::wrapped(ui, words, trail_font(), egui::Color32::PLACEHOLDER, Type::Note.line(), w);
        let body = TITLE_LINE + SUB_GAP + g.size().y;
        let (rect, resp) = self.place(ui, self.height(body), egui::Sense::hover());
        let _ = self.lit(ui, resp.id, rect, &resp, false);
        self.next_trail_h = None;
        let x = rect.left() + self.pad_x();
        let top = rect.top() + (rect.height() - body) / 2.0;
        let shown = if crate::sheet::echoes_title(ui.ctx(), title) { "" } else { title };
        let tr = ui.painter().text(pos2(x, top + TITLE_LINE / 2.0), egui::Align2::LEFT_CENTER, shown, title_font(), c(C::Ink));
        if let Some((s, quiet)) = self.next_tag.take() {
            title_tag(ui, pos2(tr.right(), top + TITLE_LINE / 2.0), &s, quiet);
        }
        let turned = mark.and_then(|m| self.known(ui.ctx(), "trail", || mark::turn(ui.ctx(), m)));
        if let Some(m) = mark {
            mark::paint_turn(ui.ctx(), ui.painter(), pos2(rect.right() - self.pad_x() - tokens::MARK / 2.0, top + TITLE_LINE / 2.0), m, tokens::MARK, turned);
        }
        ui.painter().galley(pos2(x, top + TITLE_LINE + SUB_GAP), g, ink.gamma_multiply(mark::come(turned)));
        self.tail = 0.0;
        None
    }

    pub fn info_words(&mut self, ui: &mut egui::Ui, title: &str, words: &str) {
        let words = no_blank_ends(words);
        let room = self.value_room(ui, title, 0.0);
        if !words.contains('\n') && self.words_fit(ui, words, room) {
            let _ = self.line(ui, None, title, "", false, false, c(C::Ink), |ui| show_value(ui, Show::Text(words), room));
            return;
        }
        let _ = self.words_under(ui, title, words, None, c(C::Ink2));
    }

    pub fn act(&mut self, ui: &mut egui::Ui, title: &str, sub: &str, k: crate::button::Key) -> egui::Response {
        self.line(ui, None, title, sub, false, false, c(C::Ink), |ui| crate::button::show_w(ui, k, KEY_MIN_W)).1
    }

    pub fn act_value(&mut self, ui: &mut egui::Ui, title: &str, sub: &str, value: &str, k: crate::button::Key) -> egui::Response {
        self.line(ui, None, title, sub, false, false, c(C::Ink), |ui| {
            let r = crate::button::show_w(ui, k, KEY_MIN_W);
            ui.label(egui::RichText::new(value).font(trail_font()).color(c(C::Ink2)));
            r
        })
        .1
    }

    pub fn act_path(&mut self, ui: &mut egui::Ui, title: &str, path: &str, k: crate::button::Key) -> egui::Response {
        let (row, key) = self.line(ui, None, title, path, true, false, c(C::Ink), |ui| crate::button::show_w(ui, k, KEY_MIN_W));
        let _ = crate::layer::tip(row, path);
        key
    }

    pub fn switch(&mut self, ui: &mut egui::Ui, title: &str, sub: &str, on: bool, enabled: bool) -> bool {
        self.line(ui, None, title, sub, false, false, c(C::Ink), |ui| crate::toggle::switch(ui, on, enabled).clicked()).1
    }

    pub fn with<R>(&mut self, ui: &mut egui::Ui, title: &str, sub: &str, right: impl FnOnce(&mut egui::Ui) -> R) -> R {
        self.line(ui, None, title, sub, false, false, c(C::Ink), right).1
    }

    #[allow(clippy::too_many_arguments)]
    pub fn setting<'w>(&mut self, ui: &mut egui::Ui, title: &str, edit: &mut crate::fields::SavedEdit, stored: &str, w: f32, words: SettingWords<'w>, check: impl Fn(&str) -> Result<(), &'w str>) -> Option<String> {
        let mut typed = edit.shown(stored);
        let checked = check(typed.trim());
        let ready = edit.dirty(stored) && checked.is_ok();
        let said = match checked {
            Err(why) if !why.is_empty() => Some((why, true)),
            Err(_) => None,
            Ok(()) if edit.landed && !edit.dirty(stored) => Some((words.saved, false)),
            Ok(()) => None,
        };
        let (mut press, mut enter, mut changed) = (false, false, false);
        self.with(ui, title, "", |ui| {
            press = crate::button::show_w(ui, crate::button::Key::new(words.save, crate::button::Role::Secondary).enabled(ready).why(checked.err().unwrap_or("")), words.key_w).clicked();
            if !words.unit.is_empty() {
                ui.label(egui::RichText::new(words.unit).font(Type::Note.font()).color(c(C::Ink2)));
            }
            let resp = crate::fields::small_told(ui, &mut typed, words.hint, w, said);
            changed = resp.changed();
            enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        });
        if changed {
            edit.edited(typed.clone(), stored);
        }
        let ready = edit.dirty(stored) && check(typed.trim()).is_ok();
        ((press || enter) && ready).then(|| typed.trim().to_string())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn setting_lasts(&mut self, ui: &mut egui::Ui, id: &str, title: &str, edit: &mut crate::fields::SavedEdit, stored_secs: u64, parts: &[(u64, u64)], units: &[&str], words: SettingWords<'_>) -> Option<u64> {
        let stored = stored_secs.to_string();
        let split = |secs: u64| -> Vec<String> {
            let mut rest = secs;
            parts
                .iter()
                .map(|(_, unit)| {
                    let n = rest / (*unit).max(1);
                    rest %= (*unit).max(1);
                    if n == 0 { String::new() } else { n.to_string() }
                })
                .collect()
        };
        let key = egui::Id::new(("zikaron-setting-lasts", id));
        let mut cells = ui.ctx().data(|d| d.get_temp::<Vec<String>>(key)).filter(|_| edit.typed.is_some()).unwrap_or_else(|| split(stored_secs));
        let read = crate::lasts::read(&cells, parts);
        let bad = match &read {
            crate::lasts::Read::Over(over) => over.clone(),
            _ => vec![false; parts.len()],
        };
        let total = match read {
            crate::lasts::Read::Total(n) if n > 0 => Some(n),
            _ => None,
        };
        let ready = total.is_some() && edit.dirty(&stored);
        let (mut press, mut enter) = (false, false);
        self.with(ui, title, "", |ui| {
            press = crate::button::show_w(ui, crate::button::Key::new(words.save, crate::button::Role::Secondary).enabled(ready), words.key_w).clicked();
            if edit.landed && !edit.dirty(&stored) {
                ui.label(egui::RichText::new(words.saved).font(Type::Small.font()).color(c(C::Ink2)));
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let resps = crate::lasts::boxed(ui, id, &mut cells, units, words.hint, &bad, true);
                enter = resps.iter().any(|r| r.lost_focus()) && ui.input(|i| i.key_pressed(egui::Key::Enter));
            });
        });
        for p in cells.iter_mut() {
            *p = crate::lasts::digits(p);
        }
        let now = match crate::lasts::read(&cells, parts) {
            crate::lasts::Read::Total(n) => n.to_string(),
            crate::lasts::Read::Empty => "0".to_string(),
            crate::lasts::Read::Over(_) => "-".to_string(),
        };
        if cells != split(stored_secs) {
            edit.edited(now, &stored);
        }
        ui.ctx().data_mut(|d| d.insert_temp(key, cells.clone()));
        let got = match crate::lasts::read(&cells, parts) {
            crate::lasts::Read::Total(n) if n > 0 => Some(n),
            _ => None,
        };
        let go = (press || enter) && got.is_some() && edit.dirty(&stored);
        if go {
            ui.ctx().data_mut(|d| d.remove::<Vec<String>>(key));
        }
        got.filter(|_| go)
    }

    pub fn tag_next(&mut self, tag: &str) {
        self.next_tag = Some((tag.to_string(), false));
    }

    pub fn quiet_next(&mut self, word: &str) {
        self.next_tag = Some((word.to_string(), true));
    }

    pub fn go(&mut self, ui: &mut egui::Ui, title: &str, value: &str, enabled: bool, why: &str) -> egui::Response {
        let v = if !enabled { Value::Off } else if value.is_empty() { Value::Nav } else { Value::NavWith(value) };
        let resp = self.row(ui, title, "", v);
        if !enabled && !why.is_empty() { crate::layer::tip(resp, why) } else { resp }
    }

    pub fn folder(&mut self, ui: &mut egui::Ui, label: &str, path: &str, none: &str) {
        let room = self.value_room(ui, label, GLYPH_LEAD);
        let _ = self.line(ui, Some(Lead::Glyph(Glyph::Folder)), label, "", false, false, c(C::Ink), |ui| {
            if path.trim().is_empty() {
                ui.label(egui::RichText::new(none).font(trail_font()).color(c(C::Ink3)));
            } else {
                let font = Type::MonoSmall.font();
                let shown = crate::width::elide_mid(ui, path, font.clone(), room);
                let r = ui.label(egui::RichText::new(&shown).font(font).color(c(C::Ink)));
                if shown != path {
                    let _ = crate::layer::tip(r, path);
                }
            }
        });
    }

    pub fn file(&mut self, ui: &mut egui::Ui, label: &str, name: &str, whole: &str, none: &str) {
        self.file_noted(ui, label, name, "", whole, none);
    }

    pub fn file_noted(&mut self, ui: &mut egui::Ui, label: &str, name: &str, note: &str, whole: &str, none: &str) {
        let room = self.value_room(ui, label, GLYPH_LEAD);
        let _ = self.line(ui, Some(Lead::Glyph(Glyph::File)), label, "", false, false, c(C::Ink), |ui| {
            if name.is_empty() {
                crate::paint::line(ui, none, Type::Note, c(C::Ink3), room);
            } else {
                let _ = file_name(ui, name, note, whole, room);
            }
        });
    }

    pub fn go_sub(&mut self, ui: &mut egui::Ui, title: &str, sub: &str) -> egui::Response {
        self.line(ui, None, title, sub, false, true, c(C::Ink), |_| ()).0
    }

    pub fn add_row(&mut self, ui: &mut egui::Ui, title: &str) -> egui::Response {
        let h = self.lit_height(ui, TITLE_LINE);
        let (rect, resp) = self.place(ui, h, egui::Sense::click());
        let _ = self.lit(ui, resp.id, rect, &resp, true);
        let x = rect.left() + self.pad_x();
        Self::words(ui, rect, x, title, "", false, rect.width() - 2.0 * self.pad_x(), c(C::AccentInk), None);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    pub fn add_glyph(&mut self, ui: &mut egui::Ui, glyph: Glyph, title: &str) -> egui::Response {
        let h = self.lit_height(ui, TITLE_LINE);
        let (rect, resp) = self.place(ui, h, egui::Sense::click());
        let _ = self.lit(ui, resp.id, rect, &resp, true);
        let x = rect.left() + self.pad_x();
        icons::glyph_at(ui.painter(), glyph, pos2(x + 8.0, rect.center().y), 16.0, c(C::AccentInk));
        Self::words(ui, rect, x + 26.0, title, "", false, rect.width() - 2.0 * self.pad_x() - 26.0, c(C::AccentInk), None);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    pub fn go_show(&mut self, ui: &mut egui::Ui, title: &str, show: Show) -> egui::Response {
        let room = self.width * 0.5;
        self.line(ui, None, title, "", false, true, c(C::Ink), |ui| show_value(ui, show, room)).0
    }

    pub fn danger(&mut self, ui: &mut egui::Ui, title: &str) -> egui::Response {
        self.line(ui, None, title, "", false, true, c(C::BadInk), |_| ()).0
    }

    pub fn pen(&mut self, ui: &mut egui::Ui, title: &str) -> egui::Response {
        self.line(ui, None, title, "", false, true, c(C::Pen), |_| ()).0
    }

    pub fn fold<R>(&mut self, ui: &mut egui::Ui, id_salt: &str, title: &str, summary: &str, add: impl FnOnce(&mut egui::Ui, &mut Form) -> R) -> Option<R> {
        self.fold_from(ui, id_salt, title, summary, false, add)
    }

    pub fn fold_held<R>(&mut self, ui: &mut egui::Ui, id_salt: &str, title: &str, summary: &str, open: &mut bool, add: impl FnOnce(&mut egui::Ui, &mut Form) -> R) -> Option<R> {
        let id = self.id.with(("fold", id_salt));
        ui.data_mut(|d| d.insert_temp(id, *open));
        let r = self.fold_from(ui, id_salt, title, summary, *open, add);
        *open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(*open);
        r
    }

    pub fn fold_from<R>(&mut self, ui: &mut egui::Ui, id_salt: &str, title: &str, summary: &str, open_first: bool, add: impl FnOnce(&mut egui::Ui, &mut Form) -> R) -> Option<R> {
        let id = self.id.with(("fold", id_salt));
        let h = self.height(TITLE_LINE);
        let (rect, resp) = self.place(ui, h, egui::Sense::click());
        let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(open_first);
        if resp.clicked() {
            open = !open;
            if open {
                let now = motion::now(ui.ctx());
                ui.data_mut(|d| d.insert_temp(id.with("opened-at"), now));
            }
        }
        ui.data_mut(|d| d.insert_temp(id, open));
        let t = motion::flag(ui.ctx(), id.with("t"), open, tokens::SLOW);
        let hot = self.lit(ui, resp.id, rect, &resp, false);
        let p = ui.painter().clone();
        let right = rect.right() - self.pad_x();
        icons::draw_glyph_turned(&p, Glyph::Chev, Rect::from_center_size(pos2(right - 7.5, rect.center().y), vec2(COPY_SIZE, COPY_SIZE)), c(C::Ink3), t * std::f32::consts::FRAC_PI_2);
        let x = rect.left() + self.pad_x();
        let title_w = ui.painter().layout_no_wrap(title.to_string(), title_font(), c(C::Ink)).size().x;
        let lane = (right - COPY_SIZE - TRAIL_GAP - x).max(0.0);
        let room = (lane - title_w - 16.0).max(0.0);
        let summary_w = if summary.is_empty() {
            0.0
        } else {
            paint::at(&p, ui, pos2(right - COPY_SIZE - TRAIL_GAP, rect.center().y), egui::Align2::RIGHT_CENTER, summary, Type::Note, crate::palette::mix(c(C::Ink2), c(C::Ink), hot), room).width() + 16.0
        };
        Self::words(ui, rect, x, title, "", false, (lane - summary_w).max(0.0), c(C::Ink), None);
        let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let row_tail = ((h - TITLE_LINE) / 2.0).max(0.0);
        if t <= 0.0 {
            self.tail = row_tail;
            self.fold_last = true;
            return None;
        }
        let ctx = ui.ctx().clone();
        let layer = ui.layer_id();
        let start = crate::flow::mark(&ctx, layer);
        let top0 = ui.cursor().min;
        let w = ui.available_width();
        let grow = if motion::reduced(&ctx) { if open { 1.0 } else { 0.0 } } else { t };
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(top0, vec2(w, f32::INFINITY))).layout(egui::Layout::top_down(egui::Align::Min)));
        child.spacing_mut().item_spacing.y = 0.0;
        child.multiply_opacity(t);
        let mut inner = Form {
            rows: 1,
            width: self.width,
            bottom: top0.y,
            fills: Vec::new(),
            lights: Vec::new(),
            lines: Vec::new(),
            id: id.with("rows"),
            label_w: self.label_w,
            label_max: 0.0,
            top: top0,
            group: None,
            open_row: None,
            next_key: None,
        item: None,
            quiet: false,
            sheet: self.sheet,
            next_tag: None,
        next_trail_h: None,
            tail: 0.0,
            fold_last: false,
            corner: self.corner,
        };
        let r = add(&mut child, &mut inner);
        let laid = (inner.bottom.max(child.min_rect().bottom()) - top0.y).max(0.0);
        let take = if grow >= 1.0 { laid } else { laid * grow };
        self.label_max = self.label_max.max(inner.label_max);
        if grow >= 1.0 {
            self.fills.extend(inner.fills);
            self.lights.extend(inner.lights);
        } else {
            crate::flow::clip_below(&ctx, layer, start, top0.y + take);
            crate::flow::mark_moving(&ctx);
        }
        self.lines.extend(inner.lines.into_iter().filter(|y| *y <= top0.y + take + 0.5));
        ui.advance_cursor_after_rect(Rect::from_min_size(top0, vec2(w, take)));
        self.bottom = self.bottom.max(top0.y + take);
        self.rows += 1;
        self.tail = row_tail * (1.0 - grow) + inner.tail * grow;
        self.fold_last = true;
        let now = motion::now(&ctx);
        let opened = ui.data(|d| d.get_temp::<f64>(id.with("opened-at")));
        if open && opened.is_some_and(|at| now >= at && ((now - at) as f32) < tokens::SLOW + 0.05) {
            crate::fold::reveal(ui, Rect::from_min_max(rect.min, pos2(rect.right(), top0.y + take + crate::fold::REVEAL_FOOT)));
        }
        Some(r)
    }

    pub fn details(&mut self, ui: &mut egui::Ui, id_salt: &str, title: &str, rows: &[(&str, Detail)], widest: f32) -> Option<String> {
        self.fold(ui, id_salt, title, "", |ui, f| f.detail_rows(ui, id_salt, rows, widest)).flatten()
    }

    pub fn details_held(&mut self, ui: &mut egui::Ui, id_salt: &str, title: &str, rows: &[(&str, Detail)], widest: f32, open: &mut bool) -> Option<String> {
        self.fold_held(ui, id_salt, title, "", open, |ui, f| f.detail_rows(ui, id_salt, rows, widest)).flatten()
    }

    pub fn detail_rows(&mut self, ui: &mut egui::Ui, id_salt: &str, rows: &[(&str, Detail)], widest: f32) -> Option<String> {
        let col = widest.ceil();
        let mut copied = None;
        for (i, (label, v)) in rows.iter().enumerate() {
            let lines: Vec<&str> = match v {
                Detail::Mono(s) | Detail::Figure(s) | Detail::Text(s) | Detail::Quiet(s) => s.split('\n').collect(),
            };
            let quiet = matches!(v, Detail::Quiet(_));
            let text = matches!(v, Detail::Text(_)) || quiet;
            let copies = matches!(v, Detail::Mono(_)) && !lines.iter().all(|l| l.trim().is_empty());
            let line_h = if lines.len() > 1 { 20.0 } else { 22.0 };
            let h = (lines.len() as f32 * line_h + 20.0).max(44.0);
            let (rect, _) = self.place(ui, h, egui::Sense::hover());
            let x = rect.left() + self.pad_x();
            let right = rect.right() - self.pad_x();
            let p = ui.painter().clone();
            let first_y = rect.top() + 10.0 + line_h / 2.0;
            let ly = if lines.len() > 1 { first_y } else { rect.center().y };
            p.text(pos2(x, ly), egui::Align2::LEFT_CENTER, *label, egui::FontId::new(14.0, egui::FontFamily::Proportional), c(C::Ink2));
            let key = Rect::from_center_size(pos2(right - (COPY_SIZE + 4.0) / 2.0, ly), vec2(COPY_SIZE + 4.0, COPY_SIZE + 4.0));
            let whole = lines.join("\n");
            if copies {
                let kr = ui.interact(key, self.id.with((id_salt, "copy", i)), egui::Sense::click());
                if kr.hovered() {
                    p.rect_filled(key, egui::CornerRadius::same(6), c(C::Tone));
                }
                icons::glyph_at(&p, Glyph::Copy, key.center(), COPY_SIZE, if kr.hovered() { c(C::Ink) } else { c(C::Ink3) });
                if kr.clicked() {
                    ui.ctx().copy_text(whole.clone());
                    copied = Some(whole.clone());
                }
            }
            let vx = x + col + 28.0;
            let room = (if copies { key.left() - 28.0 } else { right } - vx).max(20.0);
            let font = if text { egui::FontId::new(14.0, egui::FontFamily::Proportional) } else { Type::MonoSmall.font() };
            for (k, l) in lines.iter().enumerate() {
                let y = if lines.len() > 1 { first_y + k as f32 * line_h } else { rect.center().y };
                let shown = if text { crate::width::elide_to(ui, l, font.clone(), room) } else { crate::width::elide_mid(ui, l, font.clone(), room) };
                let at = p.text(pos2(vx, y), egui::Align2::LEFT_CENTER, &shown, font.clone(), if quiet { c(C::Ink3) } else { c(C::Ink) });
                if shown != *l {
                    let _ = crate::layer::tip(ui.interact(at, self.id.with((id_salt, "whole", i, k)), egui::Sense::hover()), *l);
                }
            }
        }
        copied
    }

    #[allow(clippy::too_many_arguments)]
    pub fn summary<R>(&mut self, ui: &mut egui::Ui, icon: Glyph, tint: Tint, title: &str, state: Option<(Mark, &str)>, sub: &str, keys: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let words = 24.0 + if sub.is_empty() { 0.0 } else { Type::Small.line() };
        let h = 18.0 * 2.0 + words.max(40.0);
        let top = ui.cursor().min.y;
        self.begin(ui, top);
        self.rows += 1;
        let rect = Rect::from_min_size(pos2(ui.max_rect().left(), top), vec2(self.width, h));
        ui.allocate_rect(rect, egui::Sense::hover());
        crate::probe::part(ui.ctx(), ui.layer_id(), rect);
        self.bottom = rect.bottom();
        self.quiet = true;
        let x = rect.left() + self.pad_x();
        let right = rect.right() - self.pad_x();
        let p = ui.painter().clone();
        let tile = Rect::from_min_size(pos2(x, rect.center().y - 20.0), vec2(40.0, 40.0));
        let (wash, ink) = match tint {
            Tint::Ok => (c(C::OkWash), c(C::Ok)),
            Tint::Blue => (c(C::AccentWash), c(C::Accent)),
            Tint::Warn => (c(C::WarnWash), c(C::Warn)),
            Tint::Bad => (c(C::BadWash), c(C::Bad)),
        };
        p.rect_filled(tile, egui::CornerRadius::same(12), wash);
        icons::glyph_at(&p, icon, tile.center(), 21.0, ink);
        let kr = Rect::from_min_max(pos2(tile.right() + 14.0, rect.top()), pos2(right, rect.bottom()));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(kr).layout(egui::Layout::right_to_left(egui::Align::Center)));
        child.spacing_mut().item_spacing.x = TRAIL_GAP;
        let r = keys(&mut child);
        let used = child.min_rect();
        let tx = tile.right() + 14.0;
        let room = ((if used.width() > 1.0 { used.left() - 14.0 } else { right }) - tx).max(0.0);
        let font = egui::FontId::new(17.0, crate::fonts::strong());
        let state_font = egui::FontId::new(15.0, crate::fonts::strong());
        let ty = rect.center().y - words / 2.0;
        let lead_w = if state.is_some() { crate::width::width_in(ui, " \u{b7} ", font.clone()) + 16.0 + 6.0 } else { 0.0 };
        let fit = crate::width::elide_to(ui, title, font.clone(), (room - lead_w).max(0.0));
        let g = p.layout_no_wrap(fit, font.clone(), c(C::Ink));
        let tw = g.size().x;
        p.galley(pos2(tx, ty + 12.0 - g.size().y / 2.0), g, c(C::Ink));
        if let Some((m, w)) = state {
            let sx = tx + tw;
            let dot = p.layout_no_wrap(" \u{b7} ".to_string(), font.clone(), c(C::Ink));
            let dw = dot.size().x;
            p.galley(pos2(sx, ty + 12.0 - dot.size().y / 2.0), dot, c(C::Ink));
            mark::paint_mark(ui.ctx(), &p, pos2(sx + dw + 8.0, ty + 12.0), m, 16.0);
            let said = crate::width::elide_to(ui, w, state_font.clone(), room - tw - lead_w);
            let cut = said != w;
            let sw = p.layout_no_wrap(said, state_font, c(C::Ink));
            let at = Rect::from_min_size(pos2(sx + dw + 16.0 + 6.0, ty + 12.0 - sw.size().y / 2.0), sw.size());
            p.galley(at.min, sw, c(C::Ink));
            if cut {
                let _ = crate::layer::tip(ui.interact(at.with_min_x(sx + dw), self.id.with(("summary-state", self.rows)), egui::Sense::hover()), w);
            }
        }
        if !sub.is_empty() {
            paint::at(&p, ui, pos2(tx, ty + 24.0 + Type::Small.line() / 2.0), egui::Align2::LEFT_CENTER, sub, Type::Small, c(C::Ink2), room);
        }
        r
    }

    pub fn facts(&mut self, ui: &mut egui::Ui, facts: &[(&str, Fact)]) {
        let h = 22.0 + 2.0 + 22.0 + 16.0;
        let top = ui.cursor().min.y;
        self.begin(ui, top);
        self.rows += 1;
        let rect = Rect::from_min_size(pos2(ui.max_rect().left(), top), vec2(self.width, h));
        ui.allocate_rect(rect, egui::Sense::hover());
        crate::probe::part(ui.ctx(), ui.layer_id(), rect);
        self.bottom = rect.bottom();
        self.quiet = true;
        let n = facts.len().max(1) as f32;
        let cw = rect.width() / n;
        let p = ui.painter().clone();
        for (i, (label, v)) in facts.iter().enumerate() {
            let x0 = rect.left() + cw * i as f32;
            if i > 0 {
                p.vline(x0, rect.top()..=rect.bottom(), egui::Stroke::new(1.0_f32, c(C::Line2)));
            }
            let x = x0 + 20.0;
            let room = (cw - 40.0).max(0.0);
            paint::at(&p, ui, pos2(x, rect.top() + 11.0), egui::Align2::LEFT_CENTER, label, Type::Tiny, c(C::Ink2), room);
            let (s, font, ink) = match v {
                Fact::Text(s) => (*s, egui::FontId::new(15.0, crate::fonts::strong()), c(C::Ink)),
                Fact::Mono(s) => (*s, egui::FontId::new(14.0, egui::FontFamily::Monospace), c(C::Ink)),
                Fact::Warn(s) => (*s, egui::FontId::new(15.0, crate::fonts::strong()), c(C::WarnInk)),
                Fact::Quiet(s) => (*s, egui::FontId::new(15.0, crate::fonts::strong()), c(C::Ink3)),
                Fact::Amount(a) => (a.shown.as_str(), egui::FontId::new(15.0, crate::fonts::strong()), c(C::Ink)),
            };
            let fit = crate::width::elide_to(ui, s, font.clone(), room);
            let drawn = p.text(pos2(x, rect.top() + 24.0 + 11.0), egui::Align2::LEFT_CENTER, fit, font, ink);
            if let Fact::Amount(a) = v {
                if a.cut() {
                    let _ = crate::layer::amount_tip(ui.interact(drawn, ui.id().with(("fact-amount", i)), egui::Sense::hover()), a);
                }
            }
        }
    }

    pub fn head(&mut self, ui: &mut egui::Ui, title: &str, sub: &str, mark: Option<Mark>, k: Option<crate::button::Key>) -> Option<egui::Response> {
        let line = mark.map(|m| (m, sub));
        let mut resp = None;
        let shown_sub = if mark.is_some() { "" } else { sub };
        self.summary(ui, Glyph::Info, Tint::Blue, title, None, shown_sub, |ui| {
            if let Some(k) = k {
                resp = Some(crate::button::show(ui, k));
            }
        });
        if let Some((m, s)) = line.filter(|(_, s)| !s.is_empty()) {
            let _ = self.info(ui, "", Show::Mark(m, s));
        }
        resp
    }

    pub fn field_tall<R>(&mut self, ui: &mut egui::Ui, label: &str, optional: Option<&str>, add: impl FnOnce(&mut egui::Ui, f32) -> R) -> R {
        let label_g = paint::galley(ui, label, Type::Body, c(C::Ink));
        let opt_w = optional.map(|o| tokens::S1 + paint::galley(ui, o, Type::Small, c(C::Ink3)).size().x).unwrap_or(0.0);
        let col = (label_g.size().x + opt_w).ceil().clamp(tokens::LABEL_W - tokens::FORM_PAD_X, tokens::LABEL_MAX_W);
        let top = ui.cursor().min.y;
        self.rule(ui, top);
        let left = ui.max_rect().left();
        let x = left + self.pad_x();
        let right = left + self.width - self.pad_x();
        let cx = x + col + tokens::S4;
        let ctl_top = top + 9.0;
        let w = (right - cx).max(40.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(cx, ctl_top), vec2(w, 4096.0))).layout(egui::Layout::top_down(egui::Align::Min)));
        let r = add(&mut child, w);
        let ch = child.min_rect().height().max(tokens::INPUT_H);
        let rect = Rect::from_min_size(pos2(left, top), vec2(self.width, (ch + 18.0).max(self.height(TITLE_LINE))));
        ui.allocate_rect(rect, egui::Sense::hover());
        crate::probe::part(ui.ctx(), ui.layer_id(), rect);
        self.bottom = rect.bottom();
        let p = ui.painter().clone();
        let ly = ctl_top + tokens::INPUT_H / 2.0;
        let lw = label_g.size().x;
        p.galley(pos2(x, ly - label_g.size().y / 2.0), label_g, c(C::Ink));
        if let Some(o) = optional {
            p.text(pos2(x + lw + tokens::S1, ly), egui::Align2::LEFT_CENTER, o, Type::Small.font(), c(C::Ink3));
        }
        r
    }

    pub fn go_glyph(&mut self, ui: &mut egui::Ui, glyph: Glyph, title: &str) -> egui::Response {
        let (resp, _) = self.line(ui, Some(Lead::Glyph(glyph)), title, "", false, true, c(C::Ink), |_| ());
        crate::probe::row(ui.ctx(), resp.rect);
        resp
    }

    pub fn field<R>(&mut self, ui: &mut egui::Ui, label: &str, optional: Option<&str>, check: Option<(&str, bool)>, add: impl FnOnce(&mut egui::Ui, f32) -> R) -> R {
        let label_g = paint::galley(ui, label, Type::Body, c(C::Ink));
        let opt_w = optional.map(|o| tokens::S1 + paint::galley(ui, o, Type::Small, c(C::Ink3)).size().x).unwrap_or(0.0);
        let col = (label_g.size().x + opt_w).ceil().clamp(tokens::LABEL_W - tokens::FORM_PAD_X, tokens::LABEL_MAX_W);
        let h = (tokens::INPUT_H + 18.0).max(self.height(TITLE_LINE));
        let (rect, _) = self.place(ui, h, egui::Sense::hover());
        let x = rect.left() + self.pad_x();
        let right = rect.right() - self.pad_x();
        let cx = x + col + tokens::S4;
        let ctl_top = rect.top() + 9.0;
        let p = ui.painter().clone();
        let ly = ctl_top + tokens::INPUT_H / 2.0;
        let lw = label_g.size().x;
        p.galley(pos2(x, ly - label_g.size().y / 2.0), label_g, c(C::Ink));
        if let Some(o) = optional {
            p.text(pos2(x + lw + tokens::S1, ly), egui::Align2::LEFT_CENTER, o, Type::Small.font(), c(C::Ink3));
        }
        let w = (right - cx).max(40.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(cx, ctl_top), vec2(w, tokens::INPUT_H))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.spacing_mut().item_spacing.x = tokens::S2;
        let r = crate::input::telling(&mut child, check.is_some_and(|(_, bad)| bad), |ui| add(ui, w));
        if let Some((s, bad)) = check.filter(|(s, _)| !s.is_empty()) {
            let control = child.min_rect().union(Rect::from_min_size(pos2(cx, ctl_top), vec2(1.0, tokens::INPUT_H)));
            let ends = x + lw + opt_w;
            crate::fields::said_at(ui, pos2(cx - tokens::S2, ly), cx - tokens::S2 - ends - tokens::S2, s, bad, control);
        }
        r
    }

    pub fn keys<R>(&mut self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let w = self.width;
        let top = ui.cursor().min.y;
        self.begin(ui, top);
        self.rows += 1;
        let rect = Rect::from_min_size(pos2(ui.max_rect().left(), top), vec2(w, tokens::KEY_H + 18.0 + 4.0));
        ui.allocate_rect(rect, egui::Sense::hover());
        crate::probe::part(ui.ctx(), ui.layer_id(), rect);
        let inner = Rect::from_min_max(pos2(rect.left() + self.pad_x(), rect.top() + 4.0), pos2(rect.right() - self.pad_x(), rect.bottom() - 18.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::right_to_left(egui::Align::Center)));
        child.spacing_mut().item_spacing.x = tokens::S2;
        let r = add(&mut child);
        self.bottom = rect.bottom();
        self.tail = rect.bottom() - inner.bottom();
        r
    }

    pub fn free<R>(&mut self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let top = ui.cursor().min.y;
        self.rule(ui, top);
        let shown = egui::Frame::new().inner_margin(egui::Margin::symmetric(self.pad_x() as i8, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(self.height(TITLE_LINE) - 20.0);
            add(ui)
        });
        self.bottom = shown.response.rect.bottom();
        self.tail = 10.0;
        crate::probe::part(ui.ctx(), ui.layer_id(), shown.response.rect);
        shown.inner
    }

    pub fn panel<R>(&mut self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let top = ui.cursor().min.y;
        self.rule(ui, top);
        let shown = egui::Frame::new().inner_margin(egui::Margin { left: self.pad_x() as i8, right: self.pad_x() as i8, top: 16, bottom: 18 }).show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        });
        self.bottom = shown.response.rect.bottom();
        self.tail = 18.0;
        crate::probe::part(ui.ctx(), ui.layer_id(), shown.response.rect);
        shown.inner
    }

    pub fn note(&mut self, ui: &mut egui::Ui, s: &str) {
        let least = self.height(TITLE_LINE);
        let top = ui.cursor().min.y;
        self.rule(ui, top);
        let left = ui.max_rect().left();
        let room = (self.width - 2.0 * self.pad_x()).max(0.0);
        let text = || egui::RichText::new(s).font(Type::Body.font()).color(c(C::Ink2)).line_height(Some(Type::Body.line()));
        let words = egui::WidgetText::from(text()).into_galley(ui, Some(egui::TextWrapMode::Wrap), room, egui::FontSelection::Default).size().y;
        let h = (words + 20.0).max(least);
        let rect = Rect::from_min_size(pos2(left, top), vec2(self.width, h));
        ui.allocate_rect(rect, egui::Sense::hover());
        crate::probe::part(ui.ctx(), ui.layer_id(), rect);
        let at = Rect::from_min_size(pos2(left + self.pad_x(), rect.center().y - words / 2.0), vec2(room, words));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::top_down(egui::Align::Min)));
        child.add(egui::Label::new(text()).wrap());
        self.bottom = rect.bottom();
        self.tail = (h - words) / 2.0;
    }

    pub fn nav_big(&mut self, ui: &mut egui::Ui, title: &str, note: &str) -> egui::Response {
        self.big(ui, None, title, note, Some(""))
    }

    pub fn big(&mut self, ui: &mut egui::Ui, lead: Option<Mark>, title: &str, note: &str, go: Option<&str>) -> egui::Response {
        let nav = go.is_some();
        let words = go.filter(|w| !w.is_empty());
        let (resp, _) = self.line(ui, lead.map(Lead::Mark), title, note, false, nav, c(C::Ink), |ui| {
            if let Some(w) = words {
                ui.label(egui::RichText::new(w).font(trail_font()).color(c(C::Ink2)));
            }
        });
        if nav {
            crate::probe::row(ui.ctx(), resp.rect);
        }
        resp
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Lead {
    Glyph(Glyph),
    Mark(Mark),
}

pub fn whole(ui: &mut egui::Ui, v: &str, w: f32) -> Option<String> {
    let key = COPY_SIZE + 4.0;
    let mut job = egui::text::LayoutJob::single_section(v.to_string(), egui::TextFormat { font_id: Type::MonoSmall.font(), color: c(C::Ink), line_height: Some(Type::MonoSmall.line()), ..Default::default() });
    job.wrap = egui::text::TextWrapping { max_width: (w - key - TRAIL_GAP).max(40.0), break_anywhere: true, ..Default::default() };
    let g = ui.painter().layout_job(job);
    let h = g.size().y.max(key);
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), egui::Sense::hover());
    ui.painter().galley(rect.left_top(), g, c(C::Ink));
    let kr = Rect::from_min_size(egui::pos2(rect.right() - key, rect.top()), vec2(key, key));
    let resp = ui.interact(kr, ui.id().with("zikaron-whole-copy"), egui::Sense::click());
    let hot = resp.hovered();
    if hot {
        ui.painter().rect_filled(kr, egui::CornerRadius::same(6), c(C::Tone));
    }
    icons::glyph_at(ui.painter(), Glyph::Copy, kr.center(), COPY_SIZE, if hot { c(C::Ink) } else { c(C::Ink3) });
    let copied = resp.clicked().then(|| {
        ui.ctx().copy_text(v.to_string());
        v.to_string()
    });
    let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    copied
}

fn show_value(ui: &mut egui::Ui, show: Show, room: f32) -> Option<String> {
    let mut copied = None;
    let mono = Type::MonoSmall.font();
    let mut copy_key = |ui: &mut egui::Ui, v: &str| {
        let (r, resp) = ui.allocate_exact_size(vec2(COPY_SIZE + 4.0, COPY_SIZE + 4.0), egui::Sense::click());
        let hot = resp.hovered();
        if hot {
            ui.painter().rect_filled(r, egui::CornerRadius::same(6), c(C::Tone));
        }
        icons::glyph_at(ui.painter(), Glyph::Copy, r.center(), COPY_SIZE, if hot { c(C::Ink) } else { c(C::Ink3) });
        if resp.clicked() {
            ui.ctx().copy_text(v.to_string());
            copied = Some(v.to_string());
        }
        let _ = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    };
    match show {
        Show::Text(v) => {
            ui.label(egui::RichText::new(crate::width::elide_to(ui, v, trail_font(), room)).font(trail_font()).color(c(C::Ink2)));
        }
        Show::Empty(v) => {
            ui.label(egui::RichText::new(v).font(trail_font()).color(c(C::Ink3)));
        }
        Show::Mono(v) => {
            ui.label(egui::RichText::new(crate::width::elide_mid(ui, v, mono.clone(), room)).font(mono).color(c(C::Ink)));
        }
        Show::Copy(v) => {
            copy_key(ui, v);
            let shown = crate::width::elide_mid(ui, v, mono.clone(), (room - (COPY_SIZE + 4.0) - TRAIL_GAP - 1.0).max(20.0));
            let r = ui.label(egui::RichText::new(&shown).font(mono).color(c(C::Ink)));
            if shown != v {
                let _ = crate::layer::tip(r, v);
            }
        }
        Show::CopyAs(shown, copied) => {
            copy_key(ui, copied);
            let fit = crate::width::elide_to(ui, shown, trail_font(), (room - (COPY_SIZE + 4.0) - TRAIL_GAP - 1.0).max(20.0));
            ui.label(egui::RichText::new(fit).font(trail_font()).color(c(C::Ink)));
        }
        Show::Short(v) => {
            copy_key(ui, v);
            let r = ui.label(egui::RichText::new(short(v)).font(mono).color(c(C::Ink)));
            let _ = crate::layer::tip(r, v);
        }
        Show::Mark(m, v) => {
            let (r, _) = ui.allocate_exact_size(vec2(tokens::MARK, tokens::MARK), egui::Sense::hover());
            let turned = mark::turn(ui.ctx(), m);
            mark::paint_turn(ui.ctx(), ui.painter(), r.center(), m, tokens::MARK, turned);
            if !v.is_empty() {
                ui.label(egui::RichText::new(crate::width::elide_to(ui, v, trail_font(), (room - tokens::MARK - TRAIL_GAP).max(20.0))).font(trail_font()).color(c(C::Ink2).gamma_multiply(mark::come(turned))));
            }
        }
        Show::MarkAmount(m, a) => {
            let (r, _) = ui.allocate_exact_size(vec2(tokens::MARK, tokens::MARK), egui::Sense::hover());
            let turned = mark::turn(ui.ctx(), m);
            mark::paint_turn(ui.ctx(), ui.painter(), r.center(), m, tokens::MARK, turned);
            let shown = ui.label(egui::RichText::new(crate::width::elide_to(ui, &a.shown, trail_font(), (room - tokens::MARK - TRAIL_GAP).max(20.0))).font(trail_font()).color(c(C::Ink2).gamma_multiply(mark::come(turned))));
            let _ = crate::layer::amount_tip(shown, a);
        }
        Show::Pill(v, tone) => {
            mark::pill(ui, v, tone);
        }
    }
    copied
}

pub struct HeroPill {
    pub words: String,
    pub tone: crate::palette::Tone,
    pub live: bool,
}

pub fn hero(ui: &mut egui::Ui, title: &str, sub: &str, struck: bool, pills: &[HeroPill]) -> Rect {
    egui::Frame::new().inner_margin(egui::Margin { left: 0, right: 0, top: 2, bottom: 6 }).show(ui, |ui| hero_row(ui, title, sub, struck, pills)).response.rect
}

fn hero_row(ui: &mut egui::Ui, title: &str, sub: &str, struck: bool, pills: &[HeroPill]) -> Rect {
    let w = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let slot = pills.iter().map(|p| mark::pill_w(ui, &p.words, p.live)).sum::<f32>() + gap * pills.len().saturating_sub(1) as f32;
    let r = ui
        .allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::right_to_left(egui::Align::Min), |ui| {
            ui.allocate_ui_with_layout(vec2(slot, 32.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for p in pills {
                    if p.live {
                        mark::pill_live(ui, &p.words, p.tone);
                    } else {
                        mark::pill(ui, &p.words, p.tone);
                    }
                }
            });
            ui.add_space(tokens::S4);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let room = ui.available_width();
                let font = egui::FontId::new(24.0, crate::fonts::strong());
                let fit = crate::width::elide_to(ui, title, font.clone(), room);
                let colour = if struck { c(C::Ink3) } else { c(C::Ink) };
                let tr = ui.add(egui::Label::new(egui::RichText::new(&fit).font(font).color(colour).line_height(Some(32.0))).wrap_mode(egui::TextWrapMode::Extend));
                if struck {
                    ui.painter().hline(tr.rect.x_range(), tr.rect.center().y, egui::Stroke::new(1.0_f32, c(C::Ink3)));
                }
                if !sub.is_empty() {
                    paint::line(ui, sub, Type::Note, c(C::Ink2), room);
                }
            });
        })
        .response
        .rect;
    r
}

#[cfg(test)]
mod hero_pill {
    use super::*;

    fn words_of(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        fn walk(s: &egui::Shape, out: &mut Vec<String>) {
            match s {
                egui::Shape::Text(t) => out.push(t.galley.job.text.clone()),
                egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        shapes.iter().for_each(|c| walk(&c.shape, &mut out));
        out
    }

    #[test]
    fn the_heads_pill_shows_its_words_whole() {
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        let plain = fonts.families[&egui::FontFamily::Proportional].clone();
        fonts.families.insert(crate::fonts::strong(), plain);
        ctx.set_fonts(fonts);
        for title in ["short", &"a very long title ".repeat(40)] {
            let out = ctx.run_ui(egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 400.0))), ..Default::default() }, |root| {
                egui::CentralPanel::default().show_inside(root, |ui| {
                    hero(ui, title, "#2", false, &[HeroPill { words: "pending on chain".to_string(), tone: crate::palette::Tone::Grey, live: false }]);
                });
            });
            assert!(words_of(&out.shapes).iter().any(|w| w == "pending on chain"), "{:?}", words_of(&out.shapes));
        }
    }
}
