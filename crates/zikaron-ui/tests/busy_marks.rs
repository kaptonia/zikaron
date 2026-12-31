use std::path::PathBuf;
use zikaron_ui::egui::{self, pos2, vec2, Color32, Pos2, Rect};
use zikaron_ui::mark::{self, Mark};
use zikaron_ui::palette::{c, mix, Tone, C};
use zikaron_ui::{button, card, fields, figcard, motion, sheet, states, table, tokens};

struct Frames {
    ctx: egui::Context,
    t: f64,
}

impl Frames {
    fn new(reduced: bool) -> Frames {
        let ctx = egui::Context::default();
        let _ = zikaron_ui::skin::dress(&ctx);
        motion::set_reduced(&ctx, reduced);
        Frames { ctx, t: 1.0 }
    }

    fn run(&mut self, dt: f64, mut add: impl FnMut(&mut egui::Ui)) -> egui::FullOutput {
        self.t += dt;
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 600.0))), time: Some(self.t), ..Default::default() };
        self.ctx.run_ui(input, |ui| {
            let _ = motion::pass(ui.ctx());
            add(ui)
        })
    }
}

fn flat(out: &egui::FullOutput) -> Vec<egui::Shape> {
    fn walk(s: &egui::Shape, out: &mut Vec<egui::Shape>) {
        match s {
            egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            x => out.push(x.clone()),
        }
    }
    let mut v = Vec::new();
    out.shapes.iter().for_each(|cs| walk(&cs.shape, &mut v));
    v
}

fn discs(out: &egui::FullOutput) -> Vec<Color32> {
    flat(out).iter().filter_map(|s| if let egui::Shape::Circle(x) = s { (x.radius > 6.0 && x.fill.a() > 0).then_some(x.fill) } else { None }).collect()
}

fn bars(out: &egui::FullOutput, fill: Color32) -> Vec<Rect> {
    flat(out).iter().filter_map(|s| if let egui::Shape::Rect(x) = s { (x.fill == fill && x.rect.height() < 5.0).then_some(x.rect) } else { None }).collect()
}

fn wait(out: &egui::FullOutput) -> std::time::Duration {
    out.viewport_output[&egui::ViewportId::ROOT].repaint_delay
}

fn tick(out: &egui::FullOutput) -> f32 {
    flat(out)
        .iter()
        .filter_map(|s| if let egui::Shape::Path(x) = s { (x.stroke.color == egui::epaint::ColorMode::Solid(c(C::Ok))).then(|| x.points.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>()) } else { None })
        .sum()
}

type Item = (u64, Mark);

fn list(ui: &mut egui::Ui, rows: &[Item]) {
    let cols = [table::col("", table::Col::Fr(1.0)), table::MARK];
    let row = |i: usize| table::Row { cells: vec![table::Cell::Text("a record".into()), table::Cell::Mark(rows[i].1)], click: false, gone: false, on: false };
    let _ = table::table_known(ui, "marks", table::Spec::new(&cols, motion::key_of(&rows.iter().map(|r| (r.0, r.1)).collect::<Vec<_>>())), rows.len(), row, &|i| rows[i].0);
}

fn playing(out: &egui::FullOutput) -> usize {
    let still = [C::OkWash, C::WarnWash, C::BadWash].map(c);
    let turning = bars(out, mix(c(C::AccentWash), c(C::Accent), 0.28)).len();
    discs(out).iter().filter(|x| !still.contains(x)).count() - turning
}

#[test]
fn a_mark_that_stops_working_plays_its_end_once() {
    let mut f = Frames::new(false);
    for _ in 0..3 {
        let out = f.run(1.0 / 60.0, |ui| list(ui, &[(1, Mark::Work), (2, Mark::Work)]));
        assert_eq!((discs(&out).len(), playing(&out), tick(&out)), (2, 0, 0.0));
    }
    let done = [(1, Mark::Ok), (2, Mark::Work)];
    let first = f.run(1.0 / 60.0, |ui| list(ui, &done));
    assert_eq!(playing(&first), 1, "the one that ended plays, the other goes on");
    assert_eq!(discs(&first)[0], c(C::AccentWash), "from the colour it had");
    assert_eq!(tick(&first), 0.0, "the check is not there yet");
    let (mut played, mut last) = (1, 0.0);
    for _ in 0..60 {
        let out = f.run(1.0 / 60.0, |ui| list(ui, &done));
        played += playing(&out);
        assert!(tick(&out) >= last, "the check only grows");
        last = tick(&out);
    }
    assert!((8..=20).contains(&played), "for about 0.3 of the beat, once: {played} frames");
    let whole = f.run(1.0 / 60.0, |ui| list(ui, &done));
    let mut g = Frames::new(false);
    assert_eq!(tick(&whole), tick(&g.run(0.0, |ui| list(ui, &done))), "it ends as the mark that never moved is drawn");
}

#[test]
fn a_mark_first_seen_ended_does_not_play() {
    let mut f = Frames::new(false);
    for _ in 0..4 {
        assert_eq!(playing(&f.run(1.0 / 60.0, |ui| list(ui, &[(1, Mark::Ok), (2, Mark::Bad)]))), 0);
    }
    let mut f = Frames::new(false);
    f.run(1.0 / 60.0, |ui| list(ui, &[(1, Mark::Work)]));
    f.run(1.0 / 60.0, |ui| states::hint(ui, "another page"));
    assert_eq!(playing(&f.run(1.0 / 60.0, |ui| list(ui, &[(1, Mark::Ok)]))), 0, "ended while it was not drawn");
}

#[test]
fn rows_that_move_or_give_way_to_others_do_not_play() {
    let mut f = Frames::new(false);
    let rows: Vec<Item> = (0..60).map(|i| (i, if i % 3 == 0 { Mark::Work } else { Mark::Ok })).collect();
    let mut at = 0.0;
    for k in 0..40 {
        at += 37.0;
        let out = f.run(1.0 / 60.0, |ui| {
            egui::ScrollArea::vertical().vertical_scroll_offset(at).show(ui, |ui| list(ui, &rows));
        });
        assert!(discs(&out).len() > 5);
        assert_eq!(playing(&out), 0, "scrolled, frame {k}");
    }
    f.run(1.0 / 60.0, |ui| list(ui, &rows[..9]));
    let turned: Vec<Item> = rows[..9].iter().rev().copied().collect();
    assert_eq!(playing(&f.run(1.0 / 60.0, |ui| list(ui, &turned))), 0, "put in another order");
    let others: Vec<Item> = (0..9).map(|i| (1000 + i, Mark::Ok)).collect();
    assert_eq!(playing(&f.run(1.0 / 60.0, |ui| list(ui, &others))), 0, "another identity's rows in the same places");
    let mut f = Frames::new(false);
    for marks in [[Mark::Work, Mark::Ok], [Mark::Ok, Mark::Work]] {
        for _ in 0..4 {
            assert_eq!(playing(&f.run(1.0 / 60.0, |ui| list(ui, &[(7, marks[0]), (7, marks[1])]))), 0, "two rows under one name are not told apart");
        }
    }
}

#[test]
fn without_a_name_a_mark_changes_at_once() {
    let mut f = Frames::new(false);
    let draw = |ui: &mut egui::Ui, m: Mark| {
        let _ = mark::mark(ui, m);
    };
    f.run(0.1, |ui| draw(ui, Mark::Work));
    assert_eq!(discs(&f.run(1.0 / 60.0, |ui| draw(ui, Mark::Ok))), vec![c(C::OkWash)]);
}

#[test]
fn under_reduced_motion_nothing_moves_and_the_end_is_at_once() {
    let mut f = Frames::new(true);
    let ground = mix(c(C::AccentWash), c(C::Accent), 0.28);
    let mut seen = Vec::new();
    for _ in 0..5 {
        let out = f.run(0.17, |ui| list(ui, &[(1, Mark::Work)]));
        seen.push((bars(&out, ground)[0], bars(&out, c(C::Accent))[0], wait(&out)));
    }
    assert!(seen[4].2 > std::time::Duration::from_secs(1), "no frame is asked for: {:?}", seen[4].2);
    let (track, light, _) = seen[0];
    assert!(seen.iter().all(|x| (x.0, x.1) == (track, light)), "it stands still");
    assert!((track.center().x - light.center().x).abs() < 0.01, "in the middle");
    let out = f.run(0.1, |ui| list(ui, &[(1, Mark::Ok)]));
    assert_eq!((playing(&out), discs(&out)), (0, vec![c(C::OkWash)]));
}

#[test]
fn the_words_drawn_with_a_mark_come_in_with_its_end() {
    let alpha = |out: &egui::FullOutput, words: &str| {
        flat(out)
            .iter()
            .find_map(|s| match s {
                egui::Shape::Text(t) if t.galley.text() == words => {
                    let own = t.galley.job.sections[0].format.color;
                    Some(if own == Color32::PLACEHOLDER { t.fallback_color.a() } else { own.a() })
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{words} is drawn"))
    };
    type Draw = fn(&mut egui::Ui, Mark, &str);
    let ways: [(&str, Draw); 5] = [
        ("mark_words", |ui, m, s| {
            let _ = mark::mark_words(ui, m, s, tokens::Type::Small, c(C::Ink), 8.0);
        }),
        ("inform", |ui, m, s| zikaron_ui::inform::mark_words(ui, m, s)),
        ("checks", |ui, m, s| states::checks(ui, &[(m, "one".into(), Some(s.into()))], false)),
        ("figure", |ui, m, s| {
            let _ = figcard::figure_card(ui, "title", "4", Some((Some(m), s)), 120.0, false);
        }),
        ("status", |ui, m, s| {
            let _ = card::status(ui, Some(m), s, "");
        }),
    ];
    let form = |ui: &mut egui::Ui, m: Mark, s: &str| {
        card::form(ui, |ui, f| {
            f.key("row");
            let _ = f.info(ui, "name", card::Show::Mark(m, s));
        })
    };
    for (name, draw) in ways {
        let mut f = Frames::new(false);
        let mut at = |dt: f64, m: Mark, s: &str| {
            let out = f.run(dt, |ui| {
                let ctx = ui.ctx().clone();
                mark::item(&ctx, "one", || draw(ui, m, s))
            });
            alpha(&out, s)
        };
        assert_eq!(at(0.1, Mark::Busy, "reading"), 255, "{name}");
        assert_eq!(at(0.1, Mark::Warn, "not read"), 0, "{name}: from nothing");
        let mid = at(0.03, Mark::Warn, "not read");
        assert!(mid > 0 && mid < 255, "{name}: on its way {mid}");
        assert_eq!(at(0.5, Mark::Warn, "not read"), 255, "{name}");
    }
    let mut f = Frames::new(false);
    f.run(0.1, |ui| form(ui, Mark::Busy, "reading"));
    assert_eq!(alpha(&f.run(0.1, |ui| form(ui, Mark::Ok, "read")), "read"), 0);
    assert_eq!(alpha(&f.run(0.5, |ui| form(ui, Mark::Ok, "read")), "read"), 255);
}

#[test]
fn the_light_goes_through_its_track_on_the_one_beat_and_never_leaves_it() {
    let mut f = Frames::new(false);
    let mut starts = Vec::new();
    for _ in 0..80 {
        let out = f.run(f64::from(tokens::CYCLE) / 72.0, |ui| sheet::busy_note(ui, "reading", false));
        let track = bars(&out, c(C::Line))[0];
        assert_eq!(track.size(), mark::TRACK);
        for light in bars(&out, c(C::Accent)) {
            assert!(track.expand(0.01).contains_rect(light) && light.width() <= track.width() * 0.45 + 0.01, "{light:?} in {track:?}");
            starts.push(light.left());
        }
    }
    let back = starts.windows(2).filter(|w| w[1] < w[0] - 0.01).count();
    assert!((1..=2).contains(&back), "left to right, once a beat: {back}");
}

#[test]
fn the_four_that_work_make_room_for_their_track() {
    let mut f = Frames::new(false);
    let out = f.run(0.4, |ui| {
        let words = zikaron_ui::paint::galley(ui, "Sending", tokens::Type::Small, Color32::BLACK).size().x;
        assert_eq!(mark::pill_w(ui, "Sending", true) - mark::pill_w(ui, "Sending", false), 22.0);
        assert_eq!(mark::pill_w(ui, "Sending", false), words + 20.0);
        let busy = button::Key::new("Send", button::Role::Guide).phase(button::Phase::Busy { frac: None });
        let bare = button::size_of(ui, &button::Key::new("Sending", button::Role::Guide)).x;
        assert_eq!(button::size_of(ui, &busy.busy_text("Sending")).x - bare, 26.0);
        let _ = mark::pill_live(ui, "Sending", Tone::Blue);
        let _ = button::show(ui, button::Key::new("Send", button::Role::Primary).phase(button::Phase::Busy { frac: None }).busy_text("Sending"));
        let _ = mark::mark(ui, Mark::Busy);
        sheet::busy_note(ui, "reading", false);
    });
    let small: Vec<egui::Vec2> = flat(&out).iter().filter_map(|s| if let egui::Shape::Rect(x) = s { (x.round_to_pixels.is_none() && x.rect.height() < 5.0 && x.rect.width() > 9.0).then_some(x.rect.size()) } else { None }).collect();
    assert!(small.len() >= 4, "{small:?}");
    let arcs = flat(&out).iter().filter(|s| matches!(s, egui::Shape::Path(p) if p.points.len() > 12)).count();
    assert_eq!(arcs, 0, "no arc is drawn");
}

#[test]
fn a_labelled_field_that_checks_is_drawn_at_the_marks_own_pace() {
    for (reduced, least) in [(false, 10), (true, 1000)] {
        let mut f = Frames::new(reduced);
        let mut text = String::new();
        let mut last = std::time::Duration::ZERO;
        for _ in 0..90 {
            let out = f.run(1.0 / 30.0, |ui| {
                let _ = fields::marked(ui, "registry", 90.0, &mut text, "0x", fields::Look::default(), Some(Mark::Busy));
            });
            last = wait(&out);
        }
        assert!(last >= std::time::Duration::from_millis(least), "reduced {reduced}: the next frame in {last:?}");
    }
}

#[test]
fn nothing_turns_round_but_the_rail_s_sync_key() {
    let crates = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for dir in ["zikaron-ui/src", "app/src", "app/src/window"] {
        for e in std::fs::read_dir(crates.join(dir)).expect("a source folder").flatten() {
            let Ok(s) = std::fs::read_to_string(e.path()) else { continue };
            found.extend(s.lines().filter(|l| l.contains("cycle(") && l.contains("TAU")).map(|_| e.file_name().to_string_lossy().into_owned()));
        }
    }
    assert_eq!(found, ["rail.rs"]);
}

#[test]
fn a_mark_shrinks_with_its_track() {
    let mut f = Frames::new(false);
    for size in [14.0_f32, 16.0, 18.0] {
        let out = f.run(0.1, |ui| mark::paint_mark(ui.ctx(), ui.painter(), pos2(100.0, 100.0), Mark::Busy, size));
        let disc = flat(&out).iter().find_map(|s| if let egui::Shape::Circle(x) = s { Some(x.radius) } else { None });
        assert_eq!(disc, Some(size / 2.0));
        let track = bars(&out, mix(c(C::WarnWash), c(C::Warn), 0.32))[0];
        assert!((track.width() - 11.0 * size / 18.0).abs() <= 1.0 && track.width() < size, "{track:?}");
    }
}
