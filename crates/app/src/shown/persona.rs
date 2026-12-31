use super::words::{human_summary, id_name};
use super::{b, list, obj, opt, s, shade, state, text, PillTone};
use crate::action::Action;
use crate::lang::{fill1, t, Key};
use crate::nav::tab as T;
use crate::shell::Shell;
use zikaron::json::Value as Json;

#[derive(Clone, Debug, PartialEq)]
pub enum Does {
    Reread,
    Sheet(Sheet),
    Send,
    Reroot,
    Act(&'static str, Action),
    Copy(String),
    Next,
    Released(bool),
}

impl Does {
    pub fn said(&self) -> String {
        match self {
            Does::Reread => "reread".to_string(),
            Does::Sheet(s) => format!("sheet:{}", s.name()),
            Does::Send => "send".to_string(),
            Does::Reroot => "reroot".to_string(),
            Does::Act(n, _) => format!("act:{n}"),
            Does::Copy(_) => "copy".to_string(),
            Does::Next => "next".to_string(),
            Does::Released(on) => format!("released:{on}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sheet {
    Name,
    Account { platform: String, handle: String },
    Key { address: String, role: String },
    Release { subject: String, what: String },
    Reseat { entry: String, what: String },
    Home,
    Enter { chain: u64 },
}

impl Sheet {
    pub fn name(&self) -> &'static str {
        match self {
            Sheet::Name => "name",
            Sheet::Account { .. } => "account",
            Sheet::Key { .. } => "key",
            Sheet::Release { .. } => "release",
            Sheet::Reseat { .. } => "reseat",
            Sheet::Home => "home",
            Sheet::Enter { .. } => "enter",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Press {
    pub name: String,
    pub word: String,
    pub on: bool,
    pub why: String,
    pub does: Does,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Mono(String),
    Quiet(String),
    Copy(String),
    Name { lay: String, copy: String },
    Switch(bool),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub name: String,
    pub title: String,
    pub sub: String,
    pub value: Option<Value>,
    pub pills: Vec<(String, PillTone)>,
    pub key: Option<Press>,
    pub key2: Option<Press>,
}

impl Line {
    fn new(name: impl Into<String>, title: impl Into<String>) -> Line {
        Line { name: name.into(), title: title.into(), sub: String::new(), value: None, pills: Vec::new(), key: None, key2: None }
    }
    fn sub(mut self, s: impl Into<String>) -> Line {
        self.sub = s.into();
        self
    }
    fn value(mut self, v: Value) -> Line {
        self.value = Some(v);
        self
    }
    fn pill(mut self, w: impl Into<String>, tone: PillTone) -> Line {
        self.pills.push((w.into(), tone));
        self
    }
    fn key(mut self, p: Press) -> Line {
        self.key = Some(p);
        self
    }
    fn key2(mut self, p: Press) -> Line {
        self.key2 = Some(p);
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub name: &'static str,
    pub title: String,
    pub head: Option<Press>,
    pub lines: Vec<Line>,
    pub empty: String,
    pub foot: String,
}

impl Block {
    fn new(name: &'static str, title: impl Into<String>) -> Block {
        Block { name, title: title.into(), head: None, lines: Vec::new(), empty: String::new(), foot: String::new() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub tab: u8,
    pub read: &'static str,
    pub blocks: Vec<Block>,
    pub reread: Press,
    pub sealed: bool,
    pub carry: Option<bool>,
}

struct Gate {
    on: bool,
    why: String,
}

fn press(name: impl Into<String>, word: &str, gate: &Gate, does: Does) -> Press {
    Press { name: name.into(), word: word.to_string(), on: gate.on, why: if gate.on { String::new() } else { gate.why.clone() }, does }
}

fn short(v: &str) -> String {
    super::short(v)
}

pub fn name_laid(name: &zikaron_glue::face::Shown) -> String {
    name.lay_alone()
}

pub fn hex20(a: &[u8; 20]) -> String {
    zikaron::hexfmt::encode(a)
}

fn span_words(s: &zikaron_glue::face::Span) -> String {
    match &s.until {
        Some(u) => format!("{} \u{b7} {}", crate::when::when(s.since.time), crate::when::when(u.time)),
        None => crate::when::when(s.since.time),
    }
}

fn spans_words(r: &zikaron_glue::face::Row) -> String {
    r.spans.iter().map(span_words).collect::<Vec<_>>().join("; ")
}

fn open_span(r: &zikaron_glue::face::Row) -> Option<&zikaron_glue::face::Span> {
    r.spans.iter().rev().find(|s| s.release.is_none())
}

pub fn chain_name(shell: &Shell, chain: u64) -> String {
    let typed = shell.settings.chain(chain).and_then(|c| c.name.clone());
    crate::readnets::chain_name(chain, typed.as_deref())
}

fn misread_said(reason: &str) -> &'static str {
    t(match reason {
        "SHAPE" => Key::PsWhyShape,
        "ROOT" => Key::PsWhyRoot,
        "AUTHOR" => Key::PsWhyAuthor,
        "SIGNATURE" => Key::PsWhySignature,
        "SUBJECT" => Key::PsWhySubject,
        _ => Key::PsUnseated,
    })
}

pub fn pending<'a>(shell: &'a Shell, table: Option<&zikaron_glue::face::Table>) -> Vec<(&'a crate::ledgerx::Row, Option<bool>)> {
    let Some((rows, _)) = shell.rows.as_ref() else { return Vec::new() };
    let mut seated: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    if let Some(tb) = table {
        seated = zikaron_glue::facegate::seated_ids(tb);
        for (e, _) in &tb.misread {
            seated.insert(e.to_ascii_lowercase());
        }
    }
    rows.iter()
        .filter(|r| r.kind == zikaron_glue::book::Kind::Face && !seated.contains(&r.id.to_ascii_lowercase()))
        .map(|r| (r, shell.queue.items.iter().find(|q| q.id == r.id).map(|q| q.step.in_flight())))
        .collect()
}

fn pending_line(shell: &Shell, row: &crate::ledgerx::Row, queued: Option<bool>, gate: &Gate, send_gate: &Gate) -> Line {
    let chain_now = shell.chain_now();
    let line = Line::new(format!("pending:{}", row.id), human_summary(row, chain_now)).sub(format!("#{}", row.seq));
    let (word, tone) = pending_state(shell, row, queued);
    let line = line.pill(t(word), tone);
    match queued {
        Some(false) => line.key(press(format!("send:{}", row.id), t(Key::U3SendTitle), send_gate, Does::Send)),
        Some(true) => line,
        None if sent_here(shell, row) => line,
        None => line.key(press(format!("reseat:{}", row.id), t(Key::PsReseat), gate, Does::Sheet(Sheet::Reseat { entry: row.id.clone(), what: human_summary(row, chain_now) }))),
    }
}

pub fn sent_here(shell: &Shell, row: &crate::ledgerx::Row) -> bool {
    shell.queue.anchored.iter().any(|(x, _)| x.eq_ignore_ascii_case(&row.id))
}

fn on_its_way(shell: &Shell, tb: &zikaron_glue::face::Table, same: impl Fn(&(&'static str, String, String)) -> bool) -> Option<(Key, PillTone)> {
    pending(shell, Some(tb)).into_iter().filter(|(r, q)| (q.is_some() || sent_here(shell, r)) && r.facts.face.as_ref().is_some_and(&same)).max_by_key(|(r, _)| r.seq).map(|(r, q)| pending_state(shell, r, q))
}

fn waits_or(line: Line, state: Option<(Key, PillTone)>, key: Press) -> Line {
    match state {
        Some((word, tone)) => line.pill(t(word), tone),
        None => line.key(key),
    }
}

fn pending_state(shell: &Shell, row: &crate::ledgerx::Row, queued: Option<bool>) -> (Key, PillTone) {
    match queued {
        Some(_) => (Key::ItemUnanchored, PillTone::Warn),
        None if sent_here(shell, row) => (Key::PsUnseated, PillTone::Grey),
        None => (Key::PsUnseated, PillTone::Warn),
    }
}

pub fn row_named(shell: &Shell, id: &str) -> String {
    let chain_now = shell.chain_now();
    shell.rows.as_ref().and_then(|(rows, _)| rows.iter().find(|r| r.id.eq_ignore_ascii_case(id))).map(|x| human_summary(x, chain_now)).unwrap_or_else(|| short(id))
}

pub fn model(shell: &Shell, tab: u8) -> Model {
    let busy = shell.tasks.in_flight(crate::task::Kind::Persona) || shell.tasks.in_flight(crate::task::Kind::FaceBooks);
    let reread = Press { name: "reread".into(), word: t(Key::PsReread).to_string(), on: !busy && shell.home.is_some(), why: String::new(), does: Does::Reread };
    let (read, table, built) = match &shell.persona {
        crate::facex::State::Read(b) => ("read", Some(&b.table), Some(b.as_ref())),
        crate::facex::State::Unread => ("unread", None, None),
        crate::facex::State::NotRead(_) => ("notRead", None, None),
    };
    let anchor = shell.anchor.map(|a| a.hex());
    let rotating = table.is_some_and(|tb| anchor.as_deref().is_some_and(|a| !tb.office.eq_ignore_ascii_case(a)));
    let gate = match (table, shell.may_write_entries_shown()) {
        (None, _) => Gate { on: false, why: t(Key::PsWhyUnread).to_string() },
        (Some(_), _) if rotating => Gate { on: false, why: t(Key::PsWhyRotating).to_string() },
        (Some(tb), _) if super::reroot::waiting(shell, tb, "reroot").is_some() => Gate { on: false, why: t(Key::FaultWhatFaceSealed).to_string() },
        (Some(_), Err(f)) => Gate { on: false, why: f.human().to_string() },
        (Some(_), Ok(())) => Gate { on: true, why: String::new() },
    };
    let sealed = table.is_some_and(|tb| zikaron_glue::facegate::sealed(tb).is_err());
    let mut carry = None;
    let blocks = match (tab, table, built) {
        (_, None, _) => {
            let mut out = vec![not_read(shell)];
            if let Some(p) = shell.face_pair.as_ref().filter(|p| p.side == crate::facex::Side::New) {
                let mut b = Block::new("cameFrom", "");
                b.lines.push(Line::new("cameFrom", t(Key::PsReroot)).value(Value::Quiet(p.other.hex())).key(press("goOn", t(Key::Continue), &Gate { on: true, why: String::new() }, Does::Reroot)));
                out.push(b);
            }
            out
        }
        (_, Some(tb), _) if sealed => vec![moved(shell, tb)],
        (T::PERSONA_NAMES, Some(tb), _) => names(shell, tb, &gate, rotating),
        (T::PERSONA_HOME, Some(tb), _) => home_tab(shell, tb, &gate, rotating),
        (_, Some(tb), Some(b)) => {
            let mut out = overview(shell, tb, b, rotating);
            if let Some((block, done)) = carry_block(shell, tb, &gate) {
                carry = Some(done);
                out.push(block);
            }
            out
        }
        (_, Some(_), None) => Vec::new(),
    };
    Model { tab, read, blocks, reread, sealed, carry }
}

fn not_read(shell: &Shell) -> Block {
    not_read_of(shell, &shell.persona)
}

fn not_read_of(shell: &Shell, state: &crate::facex::State) -> Block {
    let mut b = Block::new("unread", "");
    match state {
        crate::facex::State::NotRead(m) => {
            b.lines.push(Line::new("notRead", crate::facex::missing_said(m)).pill(t(Key::PsNotReadPill), PillTone::Warn));
            let left = match m {
                crate::facex::Missing::NoChain(l) | crate::facex::Missing::NoTable(l) => l.clone(),
                crate::facex::Missing::NoRoot => Vec::new(),
            };
            for (chain, why) in &left {
                b.lines.push(Line::new(format!("left:{chain}"), chain_name(shell, *chain)).sub(crate::facex::left_said(why)).pill(t(Key::PsLeftPill), PillTone::Warn));
            }
        }
        _ => b.lines.push(Line::new("unread", t(Key::WbNotRead)).value(Value::Quiet(String::new()))),
    }
    b
}

fn overview(shell: &Shell, tb: &zikaron_glue::face::Table, b: &crate::facex::Built, rotating: bool) -> Vec<Block> {
    let mut head = Block::new("overview", "");
    let label = shell.identities.as_ref().and_then(|r| r.now().map(|(row, _)| id_name(row))).unwrap_or_else(|| t(Key::Unnamed).to_string());
    head.lines.push(match &tb.persona {
        Some(p) => Line::new("persona", t(Key::FaceSummaryPersona)).value(Value::Name { lay: p.name.lay_alone(), copy: p.name.copy_name().to_string() }),
        None => Line::new("persona", t(Key::FaceSummaryPersona)).value(Value::Quiet(t(Key::PsNoName).to_string())),
    });
    head.lines.push(Line::new("label", t(Key::PsLabel)).value(Value::Text(label)));
    head.lines.push(Line::new("root", t(Key::IdRoot)).value(Value::Copy(tb.root.clone())));
    head.lines.push(Line::new("marker", t(Key::PsMarker)).value(Value::Copy(tb.marker.clone())));
    let generation = tb.lineage.iter().position(|l| l.key.eq_ignore_ascii_case(&tb.office)).map(|i| i + 1).unwrap_or(tb.lineage.len());
    let mut office = Line::new("office", t(Key::PsOffice)).value(Value::Mono(short(&tb.office))).pill(fill1(Key::PsGeneration, &generation.to_string()), PillTone::Grey);
    if rotating {
        office = office.pill(t(Key::PsRotating), PillTone::Warn);
    }
    head.lines.push(office);
    head.lines.push(match (home_left(shell), tb.home) {
        (Some(c), _) => Line::new("home", t(Key::PsTabHome)).value(Value::Text(chain_name(shell, c))).pill(t(Key::PsNotReadPill), PillTone::Warn),
        (None, Some(c)) => Line::new("home", t(Key::PsTabHome)).value(Value::Text(chain_name(shell, c))),
        (None, None) => Line::new("home", t(Key::PsTabHome)).value(Value::Quiet(t(Key::PsNoHome).to_string())),
    });
    let accounts = tb.faces.iter().filter(|r| r.bound && matches!(r.named, zikaron_glue::face::Named::Account { .. })).count();
    let keys = tb.faces.iter().filter(|r| r.bound && matches!(r.named, zikaron_glue::face::Named::Key { .. })).count();
    let mut faces = Line::new("faces", t(Key::PsFaces))
        .pill(fill1(Key::PsAccountsN, &accounts.to_string()), if accounts > 0 { PillTone::Ok } else { PillTone::Grey })
        .pill(fill1(Key::PsKeysN, &keys.to_string()), if keys > 0 { PillTone::Ok } else { PillTone::Grey });
    if !tb.misread.is_empty() {
        faces = faces.pill(fill1(Key::PsUnseatedN, &tb.misread.len().to_string()), PillTone::Warn);
    }
    head.lines.push(faces);
    head.lines.push(
        Line::new("readTo", t(Key::PsReadTo))
            .value(Value::Text(crate::when::when(b.moment)))
            .pill(fill1(Key::PsUnreadN, &tb.unread.to_string()), PillTone::Grey)
            .pill(fill1(Key::PsUnprovenN, &tb.unproven.to_string()), if tb.unproven > 0 { PillTone::Warn } else { PillTone::Grey }),
    );
    if let Some(h) = crate::facex::hint(tb) {
        head.lines.push(Line::new("unprovenHint", h).pill(t(Key::PsReread), PillTone::Warn));
    }
    for (chain, why) in &b.left {
        head.lines.push(Line::new(format!("left:{chain}"), chain_name(shell, *chain)).sub(crate::facex::left_said(why)).pill(t(Key::PsLeftPill), PillTone::Warn));
    }
    vec![head]
}

fn needs_home(shell: &Shell, tb: &zikaron_glue::face::Table, gate: &Gate) -> Block {
    let mut b = Block::new("homeFirst", "");
    let opening = on_its_way(shell, tb, |f| f.0 == "home");
    b.lines.push(waits_or(Line::new("homeFirst", t(Key::PsOpenFirst)), opening, press("openHome", t(Key::PsOpen), gate, Does::Sheet(Sheet::Home))));
    b
}

fn names(shell: &Shell, tb: &zikaron_glue::face::Table, gate: &Gate, rotating: bool) -> Vec<Block> {
    use zikaron_glue::face::Named;
    let mut out = Vec::new();
    if rotating {
        let mut r = Block::new("rotating", "");
        r.lines.push(Line::new("rotating", t(Key::PsWhyRotating)).pill(t(Key::PsRotating), PillTone::Warn));
        out.push(r);
    }
    let waiting = pending(shell, Some(tb));
    if !waiting.is_empty() {
        let mut w = Block::new("pending", t(Key::ItemUnanchored));
        let send_gate = Gate { on: !shell.tasks.in_flight(crate::task::Kind::Anchor), why: t(Key::U3Sending).to_string() };
        for (row, queued) in waiting {
            w.lines.push(pending_line(shell, row, queued, gate, &send_gate));
        }
        out.push(w);
    }
    if tb.home.is_none() {
        out.push(needs_home(shell, tb, gate));
        return out;
    }
    let shown = shell.settings.show_released;
    let releasing = |entry: &str| on_its_way(shell, tb, |f| f.0 == "release" && f.1.eq_ignore_ascii_case(entry));
    let mut hidden = [false; 3];
    let mut nb = Block::new("names", t(Key::FaceSummaryPersona));
    nb.head = Some(press("name", t(if tb.persona.is_some() { Key::PsChangeName } else { Key::PsSetName }), gate, Does::Sheet(Sheet::Name)));
    let ruling = tb.persona.as_ref().map(|p| p.entry.to_ascii_lowercase());
    for r in tb.faces.iter().rev() {
        let Named::Persona(n) = &r.named else { continue };
        for s in r.spans.iter().rev() {
            let current = s.until.is_none() && ruling.as_deref() == Some(&s.entry.to_ascii_lowercase());
            if !current && !shown {
                hidden[0] = true;
                continue;
            }
            let mut l = Line::new(format!("name:{}", s.entry), n.lay_alone()).sub(span_words(s));
            l = if s.until.is_some() {
                l.pill(t(Key::PsReleased), PillTone::Grey)
            } else if current {
                l.pill(t(Key::IdIsCurrent), PillTone::Ok)
            } else {
                l.pill(t(Key::BadgeLive), PillTone::Blue)
            };
            if s.release.is_none() && s.until.is_none() {
                l = waits_or(l, releasing(&s.entry), press(format!("release:{}", s.entry), t(Key::FaceSummaryRelease), gate, Does::Sheet(Sheet::Release { subject: s.entry.clone(), what: n.lay_alone() })));
            }
            nb.lines.push(l);
        }
    }
    nb.empty = t(if hidden[0] { Key::PsNoNamesLive } else { Key::PsNoNames }).to_string();
    out.push(nb);
    let mut ab = Block::new("accounts", t(Key::PsAccounts));
    ab.head = Some(press("account", t(Key::PsBindAccount), gate, Does::Sheet(Sheet::Account { platform: String::new(), handle: String::new() })));
    for r in &tb.faces {
        let Named::Account { platform, handle } = &r.named else { continue };
        let mut l = Line::new(format!("account:{platform}:{handle}"), format!("{platform} \u{b7} {handle}")).sub(spans_words(r));
        if let (true, Some(s)) = (r.bound, open_span(r)) {
            l = waits_or(l.pill(t(Key::BadgeLive), PillTone::Ok), releasing(&s.entry), press(format!("release:{}", s.entry), t(Key::FaceSummaryRelease), gate, Does::Sheet(Sheet::Release { subject: s.entry.clone(), what: format!("{platform} \u{b7} {handle}") })));
        } else if shown {
            let binding = on_its_way(shell, tb, |f| f.0 == "account" && f.1 == *platform && f.2 == *handle);
            l = waits_or(l.pill(t(Key::PsReleased), PillTone::Grey), binding, press(format!("rebind:{platform}:{handle}"), t(Key::PsRebind), gate, Does::Sheet(Sheet::Account { platform: platform.clone(), handle: handle.clone() })));
        } else {
            hidden[1] = true;
            continue;
        }
        ab.lines.push(l);
    }
    ab.empty = t(if hidden[1] { Key::PsNoAccountsLive } else { Key::PsNoAccounts }).to_string();
    out.push(ab);
    let mut kb = Block::new("keys", t(Key::Address));
    kb.head = Some(press("key", t(Key::PsBindKey), gate, Does::Sheet(Sheet::Key { address: String::new(), role: String::new() })));
    for r in &tb.faces {
        let Named::Key { address, role } = &r.named else { continue };
        let mut l = Line::new(format!("key:{address}:{role}"), format!("{} \u{b7} {role}", short(address))).sub(spans_words(r));
        if let (true, Some(s)) = (r.bound, open_span(r)) {
            l = waits_or(l.pill(t(Key::BadgeLive), PillTone::Ok), releasing(&s.entry), press(format!("release:{}", s.entry), t(Key::FaceSummaryRelease), gate, Does::Sheet(Sheet::Release { subject: s.entry.clone(), what: format!("{} \u{b7} {role}", short(address)) })));
        } else if shown {
            let binding = on_its_way(shell, tb, |f| f.0 == "key" && f.1.eq_ignore_ascii_case(address) && f.2 == *role);
            l = waits_or(l.pill(t(Key::PsReleased), PillTone::Grey), binding, press(format!("rebind:{address}:{role}"), t(Key::PsRebind), gate, Does::Sheet(Sheet::Key { address: address.clone(), role: role.clone() })));
        } else {
            hidden[2] = true;
            continue;
        }
        kb.lines.push(l);
    }
    kb.empty = t(if hidden[2] { Key::PsNoKeysLive } else { Key::PsNoKeys }).to_string();
    out.push(kb);
    if !tb.misread.is_empty() {
        let mut ub = Block::new("unseated", t(Key::PsUnseated));
        for (entry, reason) in &tb.misread {
            let what = row_named(shell, entry);
            ub.lines.push(Line::new(format!("unseated:{entry}"), what.clone()).sub(misread_said(reason)).key(press(format!("reseat:{entry}"), t(Key::PsReseat), gate, Does::Sheet(Sheet::Reseat { entry: entry.clone(), what }))));
        }
        out.push(ub);
    }
    let mut rb = Block::new("released", "");
    rb.lines.push(Line::new("showReleased", t(Key::PsShowReleased)).value(Value::Switch(shown)).key(press("showReleased", t(Key::PsShowReleased), &Gate { on: !shell.seat_unseated(), why: String::new() }, Does::Released(!shown))));
    out.push(rb);
    out
}

fn book_state(b: &crate::facex::Book, root_key_here: bool, before: Option<[u8; 20]>, handed: Option<[u8; 20]>) -> (String, PillTone, Option<Result<(), String>>, Option<String>) {
    use crate::rotatex::{Closed, Enrol};
    match b {
        crate::facex::Book::Off => (t(Key::FaceLeftNoBook).to_string(), PillTone::Grey, None, None),
        crate::facex::Book::Wrong => (t(Key::FaceLeftBookWrong).to_string(), PillTone::Bad, None, None),
        crate::facex::Book::Unread(f) => (t(Key::FaceLeftBookUnread).to_string(), PillTone::Warn, None, Some(f.human().to_string())),
        crate::facex::Book::Read { under, plan } => {
            let held = under.map(|k| short(&hex20(&k)));
            match plan {
                Ok(Enrol::Held) => (t(Key::PsHeld).to_string(), PillTone::Ok, None, held),
                Ok(Enrol::Declare) | Ok(Enrol::Accede) => (t(Key::PsNotEntered).to_string(), PillTone::Warn, Some(if root_key_here { Ok(()) } else { Err(t(Key::PsRootKeyAbsent).to_string()) }), held),
                Err(Closed::OtherKey(k)) if handed == Some(*k) => (t(Key::PsHandedTakenUp).to_string(), PillTone::Ok, None, held),
                Err(Closed::OtherKey(k)) if before.is_some_and(|b| b != *k) => (t(Key::PsTakenUp).to_string(), PillTone::Bad, None, held),
                Err(Closed::OtherKey(_)) => (t(Key::PsOldKey).to_string(), PillTone::Warn, None, held),
                Err(Closed::RootElsewhere(_)) => (t(Key::PsRootElsewhere).to_string(), PillTone::Bad, Some(Err(t(Key::FaultNextBookClosed).to_string())), held),
                Err(Closed::OfficeEntered) => (t(Key::PsOfficeEntered).to_string(), PillTone::Bad, Some(Err(t(Key::FaultNextBookClosed).to_string())), held),
            }
        }
    }
}

fn home_tab(shell: &Shell, tb: &zikaron_glue::face::Table, gate: &Gate, rotating: bool) -> Vec<Block> {
    let mut out = Vec::new();
    let mut head = Block::new("home", "");
    let move_key = press("openHome", t(if tb.home.is_some() { Key::PsMove } else { Key::PsOpen }), gate, Does::Sheet(Sheet::Home));
    let opening = on_its_way(shell, tb, |f| f.0 == "home");
    let mut line = match (home_left(shell), tb.home) {
        (Some(c), _) => Line::new("home", chain_name(shell, c)).pill(t(Key::PsNotReadPill), PillTone::Warn),
        (None, Some(c)) => Line::new("home", chain_name(shell, c)).pill(t(Key::PsTabHome), PillTone::Ok),
        (None, None) => Line::new("home", t(Key::PsNoHome)),
    };
    if let Some(o) = tb.homes.last() {
        line = line.sub(crate::when::when(o.time));
    }
    if rotating {
        line = line.pill(t(Key::PsRotating), PillTone::Warn);
    }
    head.lines.push(waits_or(line, opening, move_key));
    if let (Some(h), Some(a)) = (tb.home, shell.settings.chain_id()) {
        if h != a {
            head.lines.push(Line::new("anchorChain", t(Key::PsAnchorChain)).value(Value::Text(chain_name(shell, a))).pill(t(Key::PsNotHome), PillTone::Warn));
        }
    }
    out.push(head);
    let homes_waiting: Vec<(&crate::ledgerx::Row, Option<bool>)> = pending(shell, Some(tb)).into_iter().filter(|(r, _)| r.facts.face.as_ref().is_some_and(|(shape, _, _)| *shape == "home")).collect();
    if !homes_waiting.is_empty() {
        let mut w = Block::new("pending", t(Key::ItemUnanchored));
        let send_gate = Gate { on: !shell.tasks.in_flight(crate::task::Kind::Anchor), why: t(Key::U3Sending).to_string() };
        for (row, queued) in homes_waiting {
            w.lines.push(pending_line(shell, row, queued, gate, &send_gate));
        }
        out.push(w);
    }
    let mut books = Block::new("books", t(Key::PsBooks));
    books.empty = t(Key::WbNotRead).to_string();
    if let Some(fb) = shell.face_books.as_ref() {
        let before = crate::action::seat_before(shell).map(|a| a.0);
        let handed = shell.handed.as_deref().and_then(crate::key::Address::parse).map(|a| a.0);
        for (chain, b) in &fb.chains {
            let (said, tone, enter, held) = book_state(b, fb.root_key_here, before, handed);
            let mut l = Line::new(format!("book:{chain}"), chain_name(shell, *chain)).pill(said, tone);
            if tb.home == Some(*chain) {
                l = l.sub(t(Key::PsTabHome));
            }
            if let Some(h) = held {
                l = l.value(Value::Mono(h));
            }
            if let Some(e) = enter {
                l = match &e {
                    Err(why) => l.sub(why.clone()).key(press(format!("reroot:{chain}"), t(Key::PsReroot), gate, Does::Reroot)),
                    Ok(()) if rotating => l.key(press(format!("enter:{chain}"), t(Key::PsEnter), &Gate { on: false, why: t(Key::PsWhyRotating).to_string() }, Does::Sheet(Sheet::Enter { chain: *chain }))),
                    Ok(()) => l.key(press(format!("enter:{chain}"), t(Key::PsEnter), &Gate { on: shell.may_write_entries_shown().is_ok() && !shell.tasks.in_flight(crate::task::Kind::Rotate), why: t(Key::U3Sending).to_string() }, Does::Sheet(Sheet::Enter { chain: *chain }))),
                };
            }
            books.lines.push(l);
        }
    }
    out.push(books);
    if !tb.homes.is_empty() {
        let mut hb = Block::new("homes", t(Key::PsHomes));
        for o in tb.homes.iter().rev() {
            hb.lines.push(Line::new(format!("opening:{}", o.entry), chain_name(shell, o.chain)).sub(crate::when::when(o.time)).value(Value::Copy(o.tx.clone())));
        }
        out.push(hb);
    }
    match shell.face_pair.as_ref() {
        Some(p) if p.side == crate::facex::Side::New => out.push(came_from(shell, tb, p)),
        pair => out.push(reroot_block(shell, tb, gate, pair)),
    }
    out
}

fn home_left(shell: &Shell) -> Option<u64> {
    let ledger_home = shell.rows.as_ref().and_then(|(rows, _)| {
        rows.iter().filter(|r| r.kind == zikaron_glue::book::Kind::Face).filter_map(|r| r.facts.face.as_ref().filter(|(s, _, _)| *s == "home").and_then(|(_, c, _)| c.parse::<u64>().ok()).map(|c| (r.seq, c))).max().map(|(_, c)| c)
    })?;
    match &shell.persona {
        crate::facex::State::Read(b) if b.left.iter().any(|(c, _)| *c == ledger_home) => Some(ledger_home),
        _ => None,
    }
}

fn reroot_block(shell: &Shell, tb: &zikaron_glue::face::Table, gate: &Gate, pair: Option<&crate::facex::Pair>) -> Block {
    let mut b = Block::new("reroot", t(Key::PsReroot));
    let left_home = home_left(shell).is_some();
    let elsewhere = shell.face_books.as_ref().is_some_and(|fb| fb.chains.iter().any(|(c, b)| Some(*c) != tb.home && matches!(b, crate::facex::Book::Read { plan: Ok(crate::rotatex::Enrol::Held), .. })));
    let g = match (tb.home, left_home) {
        (_, true) if elsewhere => Gate { on: false, why: t(Key::PsHomeLeft).to_string() },
        (_, true) => Gate { on: false, why: t(Key::PsNoHomeToMove).to_string() },
        (None, false) => Gate { on: false, why: t(Key::PsOpenFirst).to_string() },
        (Some(_), false) => Gate { on: gate.on, why: gate.why.clone() },
    };
    let line = Line::new("newRoot", t(Key::PsNewRoot));
    b.lines.push(match pair {
        None => line.value(Value::Quiet(t(Key::PsNotMoved).to_string())).key(press("reroot", t(Key::PsReroot), &g, Does::Reroot)),
        Some(p) => line.value(Value::Mono(short(&p.other.hex()))).pill(t(Key::PsUnderWay), PillTone::Blue).key(press("goOn", t(Key::Continue), &Gate { on: true, why: String::new() }, Does::Reroot)),
    });
    b
}

fn came_from(shell: &Shell, tb: &zikaron_glue::face::Table, p: &crate::facex::Pair) -> Block {
    let mut b = Block::new("cameFrom", "");
    let named_here = p.table().and_then(|o| o.reroot.as_ref()).is_some_and(|l| l.other.eq_ignore_ascii_case(&tb.root));
    let title = t(if tb.origin.is_some() {
        Key::PsCameFrom
    } else if named_here {
        Key::PsMovedHere
    } else {
        Key::PsReroot
    });
    let mut l = Line::new("cameFrom", title).value(Value::Quiet(p.other.hex()));
    l = match p.joined(&shell.persona) {
        Some(true) => l.pill(t(Key::PsChecked), PillTone::Grey),
        _ => l.key(press("goOn", t(Key::Continue), &Gate { on: true, why: String::new() }, Does::Reroot)),
    };
    b.lines.push(l);
    b
}

fn moved(shell: &Shell, tb: &zikaron_glue::face::Table) -> Block {
    let mut b = Block::new("moved", "");
    let Some(link) = tb.reroot.as_ref() else { return b };
    let joined = shell.face_pair.as_ref().filter(|p| p.side == crate::facex::Side::Old).and_then(|p| p.joined(&shell.persona));
    let mut l = Line::new("movedTo", t(Key::PsMovedTo)).sub(format!("{} \u{b7} {}", crate::when::when(link.since.time), chain_name(shell, link.since.chain))).value(Value::Mono(link.other.clone()));
    let held = crate::key::Address::parse(&link.other).is_some_and(|to| shell.identities.as_ref().is_some_and(|reg| reg.rows.iter().any(|r| r.seats().into_iter().any(|s| r.address(s) == Some(to)))));
    let go_on = press("goOn", t(Key::Continue), &Gate { on: true, why: String::new() }, Does::Reroot);
    l = match joined {
        Some(true) => l.pill(t(Key::PsChecked), PillTone::Ok),
        Some(false) => l.pill(t(Key::PsNotAnswered), PillTone::Warn),
        None => l.pill(t(Key::PsNotReadPill), PillTone::Warn),
    };
    if joined != Some(true) && held {
        l = l.key(go_on);
    }
    b.lines.push(l);
    b
}

fn carry_block(shell: &Shell, tb: &zikaron_glue::face::Table, gate: &Gate) -> Option<(Block, bool)> {
    use zikaron_glue::face::Named;
    let pair = shell.face_pair.as_ref().filter(|p| p.side == crate::facex::Side::New)?;
    if pair.joined(&shell.persona) != Some(true) {
        return None;
    }
    let old = pair.table()?;
    let waiting = pending(shell, Some(tb));
    let wait = |shape: &str, a: &str, b: &str| waiting.iter().find(|(r, _)| r.facts.face.as_ref().is_some_and(|(s, x, y)| *s == shape && (shape == "persona" || (x.eq_ignore_ascii_case(a) && y == b)))).copied();
    let mut blk = Block::new("carry", t(Key::PsCarry));
    let mut done = true;
    let state = |l: Line, has: Option<bool>, waits: Option<(&crate::ledgerx::Row, Option<bool>)>| -> (Line, bool) {
        match (has, waits) {
            (Some(bound), _) => (l.pill(t(if bound { Key::BadgeLive } else { Key::PsReleased }), if bound { PillTone::Ok } else { PillTone::Grey }), true),
            (None, Some((row, queued))) => {
                let (word, tone) = pending_state(shell, row, queued);
                (l.pill(t(word), tone), false)
            }
            (None, None) => (l, false),
        }
    };
    if let Some(p) = &old.persona {
        let has = tb.faces.iter().find(|r| matches!(&r.named, Named::Persona(n) if n.copy_name() == p.name.copy_name())).map(|r| r.bound);
        let (mut l, ok) = state(Line::new("carry:name", t(Key::FaceSummaryPersona)).value(Value::Name { lay: p.name.lay_alone(), copy: p.name.copy_name().to_string() }), has, wait("persona", "", ""));
        if has.is_none() && wait("persona", "", "").is_none() {
            l = l.key(press("carry:name", t(Key::PsSetAsName), gate, Does::Act("faceName", Action::FaceName { name: p.name.copy_name().to_string() })));
        }
        done &= ok;
        blk.lines.push(l);
    }
    for r in old.faces.iter().filter(|r| r.bound) {
        match &r.named {
            Named::Account { platform, handle } => {
                let has = tb.faces.iter().find(|x| matches!(&x.named, Named::Account { platform: p, handle: h } if p == platform && h == handle)).map(|x| x.bound);
                let w = wait("account", platform, handle);
                let (mut l, ok) = state(Line::new(format!("carry:account:{platform}:{handle}"), t(Key::PsAccounts)).value(Value::Text(format!("{platform} \u{b7} {handle}"))), has, w);
                if has.is_none() && w.is_none() {
                    l = l
                        .key(press(format!("carry:bind:{platform}:{handle}"), t(Key::PsBind), gate, Does::Act("faceAccount", Action::FaceAccount { platform: platform.clone(), handle: handle.clone(), note: String::new() })))
                        .key2(press(format!("carry:marker:{platform}:{handle}"), t(Key::PsCopyMarker), &Gate { on: true, why: String::new() }, Does::Copy(tb.marker.clone())));
                }
                done &= ok;
                blk.lines.push(l);
            }
            Named::Key { address, role } => {
                let has = tb.faces.iter().find(|x| matches!(&x.named, Named::Key { address: a, role: ro } if a.eq_ignore_ascii_case(address) && ro == role)).map(|x| x.bound);
                let w = wait("key", address, role);
                let (mut l, ok) = state(Line::new(format!("carry:key:{address}:{role}"), t(Key::Address)).value(Value::Mono(format!("{} \u{b7} {role}", short(address)))), has, w);
                if has.is_none() && w.is_none() {
                    l = l.key(press(format!("carry:bind:{address}:{role}"), t(Key::PsBind), gate, Does::Sheet(Sheet::Key { address: address.clone(), role: role.clone() })));
                }
                done &= ok;
                blk.lines.push(l);
            }
            Named::Persona(_) => {}
        }
    }
    (!blk.lines.is_empty()).then_some((blk, done))
}

pub fn other_block(shell: &Shell, first: &crate::facex::State, moves: &[crate::facex::Hop], at: usize) -> Block {
    use zikaron_glue::face::Named;
    let mut b = Block::new("otherFaces", t(Key::PsFacesOf));
    let at = at.min(moves.len());
    let state = if at == 0 { first } else { &moves[at - 1].state };
    let next = moves.get(at);
    let built = match state {
        crate::facex::State::Read(x) => x.as_ref(),
        crate::facex::State::NotRead(_) => {
            let mut n = not_read_of(shell, state);
            n.name = "otherFaces";
            n.title = t(Key::PsFacesOf).to_string();
            return n;
        }
        crate::facex::State::Unread => {
            b.lines.push(Line::new("unread", t(Key::WbNotRead)).value(Value::Quiet(String::new())));
            return b;
        }
    };
    let tb = &built.table;
    let mut sealed_joined = false;
    if let Some(l) = tb.reroot.as_ref() {
        b.lines.push(match next {
            Some(h) if h.again => Line::new("walkStop", t(Key::PsWalkStop)).value(Value::Mono(h.root.hex())),
            Some(h) if h.joined == Some(true) => {
                sealed_joined = true;
                Line::new("movedTo", t(Key::PsMovedTo)).value(Value::Mono(l.other.clone())).pill(t(Key::PsChecked), PillTone::Ok).key(press("openNew", t(Key::PsOpenNewRoot), &Gate { on: true, why: String::new() }, Does::Next))
            }
            Some(h) if h.joined == Some(false) => Line::new("movedTo", t(Key::PsSaysMovedTo)).value(Value::Mono(l.other.clone())).pill(t(Key::PsNotAnswered), PillTone::Warn),
            Some(_) => Line::new("movedTo", t(Key::PsSaysMovedTo)).value(Value::Mono(l.other.clone())).pill(t(Key::PsNotReadPill), PillTone::Warn),
            None => Line::new("walkStop", t(Key::PsWalkStop)).value(Value::Mono(l.other.clone())),
        });
    }
    let live = |bound: bool| match (bound, sealed_joined) {
        (true, true) => (t(Key::PsWhenSealed), PillTone::Grey),
        (true, false) => (t(Key::BadgeLive), PillTone::Ok),
        (false, _) => (t(Key::PsReleased), PillTone::Grey),
    };
    b.lines.push(match &tb.persona {
        Some(p) if sealed_joined => Line::new("persona", t(Key::FaceSummaryPersona)).value(Value::Name { lay: p.name.lay_alone(), copy: p.name.copy_name().to_string() }).pill(t(Key::PsWhenSealed), PillTone::Grey),
        Some(p) => Line::new("persona", t(Key::FaceSummaryPersona)).value(Value::Name { lay: p.name.lay_alone(), copy: p.name.copy_name().to_string() }),
        None => Line::new("persona", t(Key::FaceSummaryPersona)).value(Value::Quiet(t(Key::PsNoName).to_string())),
    });
    b.lines.push(Line::new("marker", t(Key::PsMarker)).value(Value::Copy(tb.marker.clone())));
    let mut any_account = false;
    for r in &tb.faces {
        let (name, title) = match &r.named {
            Named::Account { platform, handle } => {
                any_account = true;
                (format!("account:{platform}:{handle}"), format!("{} \u{b7} {platform} \u{b7} {handle}", t(Key::PsAccounts)))
            }
            Named::Key { address, role } => (format!("key:{address}:{role}"), format!("{} \u{b7} {} \u{b7} {role}", t(Key::Address), short(address))),
            Named::Persona(_) => continue,
        };
        let state = live(r.bound);
        b.lines.push(Line::new(name, title).sub(spans_words(r)).pill(state.0, state.1));
    }
    if any_account {
        b.foot = t(Key::PsHalfProof).to_string();
    }
    b.lines.push(match tb.home {
        Some(c) => Line::new("home", t(Key::PsTabHome)).value(Value::Text(chain_name(shell, c))),
        None => Line::new("home", t(Key::PsTabHome)).value(Value::Quiet(t(Key::PsNoHome).to_string())),
    });
    b.lines.push(Line::new("office", t(Key::PsOffice)).value(Value::Copy(tb.office.clone())));
    b.lines.push(Line::new("lineage", t(Key::Lineage)).value(Value::Mono(tb.lineage.iter().map(|l| short(&l.key)).collect::<Vec<_>>().join(" \u{2192} "))));
    b.lines.push(
        Line::new("readTo", t(Key::PsReadTo))
            .value(Value::Text(crate::when::when(built.moment)))
            .pill(fill1(Key::PsUnreadN, &tb.unread.to_string()), PillTone::Grey)
            .pill(fill1(Key::PsUnprovenN, &tb.unproven.to_string()), if tb.unproven > 0 { PillTone::Warn } else { PillTone::Grey }),
    );
    if let Some(h) = crate::facex::hint(tb) {
        b.lines.push(Line::new("unprovenHint", h).pill(t(Key::PsReread), PillTone::Warn));
    }
    b.lines.push(Line::new("basis", t(Key::PsBasis)).value(Value::Text(tb.basis.iter().map(|x| chain_name(shell, x.chain)).collect::<Vec<_>>().join(t(Key::ListJoin)))));
    for (chain, why) in &built.left {
        b.lines.push(Line::new(format!("left:{chain}"), chain_name(shell, *chain)).sub(crate::facex::left_said(why)).pill(t(Key::PsLeftPill), PillTone::Warn));
    }
    b
}

fn sheet_out(x: &Sheet) -> Json {
    let mut m = vec![("name", s(x.name()))];
    match x {
        Sheet::Account { platform, handle } => m.extend([("platform", s(platform)), ("handle", s(handle))]),
        Sheet::Key { address, role } => m.extend([("address", s(address)), ("role", s(role))]),
        Sheet::Release { subject, what } => m.extend([("subject", s(subject)), ("what", s(what))]),
        Sheet::Reseat { entry, what } => m.extend([("entry", s(entry)), ("what", s(what))]),
        Sheet::Enter { chain } => m.push(("chain", super::n(*chain))),
        Sheet::Name | Sheet::Home => {}
    }
    obj(m)
}

fn press_out(p: &Press) -> Json {
    let sheet = match &p.does {
        Does::Sheet(x) => Some(x),
        _ => None,
    };
    let copy = match &p.does {
        Does::Copy(x) => Some(x),
        _ => None,
    };
    obj(vec![("name", s(&p.name)), ("word", s(&p.word)), ("on", b(p.on)), ("why", s(&p.why)), ("does", s(Does::said(&p.does))), ("sheet", opt(sheet, sheet_out)), ("copy", text(copy))])
}

fn line_out(l: &Line) -> Json {
    let (kind, said, copy, on) = match &l.value {
        None => (None, None, None, None),
        Some(Value::Text(x)) => (Some("text"), Some(x), None, None),
        Some(Value::Mono(x)) => (Some("mono"), Some(x), None, None),
        Some(Value::Quiet(x)) => (Some("quiet"), Some(x), None, None),
        Some(Value::Copy(x)) => (Some("copy"), Some(x), Some(x), None),
        Some(Value::Name { lay, copy }) => (Some("name"), Some(lay), Some(copy), None),
        Some(Value::Switch(on)) => (Some("switch"), None, None, Some(*on)),
    };
    obj(vec![
        ("name", s(&l.name)),
        ("title", s(&l.title)),
        ("sub", s(&l.sub)),
        ("value", text(kind)),
        ("said", text(said)),
        ("copy", text(copy)),
        ("on", opt(on, b)),
        ("pills", list(&l.pills, |(w, tone)| state(w, shade(*tone), ""))),
        ("key", opt(l.key.as_ref(), press_out)),
        ("key2", opt(l.key2.as_ref(), press_out)),
    ])
}

pub fn block_out(x: &Block) -> Json {
    obj(vec![
        ("name", s(x.name)),
        ("title", s(&x.title)),
        ("head", opt(x.head.as_ref(), press_out)),
        ("lines", list(&x.lines, line_out)),
        ("empty", s(&x.empty)),
        ("foot", s(&x.foot)),
    ])
}

pub fn out(shell: &Shell, tab: u8) -> Json {
    let m = model(shell, tab);
    obj(vec![
        ("tab", super::n(u64::from(m.tab))),
        ("read", s(m.read)),
        ("sealed", b(m.sealed)),
        ("carry", opt(m.carry, b)),
        ("reread", press_out(&m.reread)),
        ("blocks", list(&m.blocks, block_out)),
        ("reroot", opt(super::reroot::flow(shell).as_ref(), super::reroot::out)),
    ])
}
