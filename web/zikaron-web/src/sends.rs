use crate::chain::{bare, words_of, Checked, Look, Missed, Read};
use crate::links::{bound, named_by, named_in};
use crate::pay;
use crate::plan::{Plan, Row as Planned};
use crate::records::{digest_of, record_name};
use crate::reads::{all, both, Part};
use crate::say::{int, list, maybe, obj, text, Fault};
use crate::web::{read_value, Go, Web};
use crate::who::Who;
use std::time::Duration;
use zikaron::hexfmt;
use zikaron::json::Value;
use zikaron_ledger::book::{self, Entry, Kind, Law};
use zikaron_ledger::face::{self, Consent, Named, Writer};
use zikaron_ledger::facegate::{self, Barred};
use zikaron_vault::queue::{self, Step};
use zikaron_vault::unfetched;
use zikaron_webread::nonce::Own;
use zikaron_webread::send::{estimate_call, nonce_params, Confirm, Fees, RECEIPT_BACKOFF};
use zikaron_webread::trouble::Code;
use zikaron_webread::wire::W;
use zikaron_webread::{Question, Told};

const TOGETHER: usize = 100;
const RECEIPT_WAIT: Duration = Duration::from_secs(60);
const TRANSFER_WAIT: Duration = Duration::from_secs(180);
const SEAT_BEAT_MS: u64 = 4_000;
const SEAT_WAIT_MS: u64 = 150_000;
const FENCE_BEAT_MS: u64 = 3_000;
const FENCE_BEATS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Road {
    Link,
    Record,
}

impl Road {
    pub fn send(self) -> &'static str {
        match self {
            Road::Link => "link-send",
            Road::Record => "record-send",
        }
    }

    pub fn go(self) -> &'static str {
        match self {
            Road::Link => "link-go",
            Road::Record => "record-go",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum What {
    Genesis,
    Works,
    Home,
    Account { platform: String, handle: String },
    Bind { role: String, address: String },
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Wait,
    Run,
    Done,
    Fail,
}

#[derive(Clone, Debug)]
pub(crate) struct Row {
    what: What,
    ids: Vec<String>,
    planned: Option<Planned>,
    tx: Option<String>,
    state: State,
    lamp: Option<&'static str>,
    fees: Fees,
}

#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub road: Road,
    id: u64,
    rows: Vec<Row>,
    resumed: bool,
    halted: bool,
    fault: Option<Fault>,
}

#[derive(Clone, Debug)]
pub(crate) struct Quote {
    road: Road,
    rows: Vec<Row>,
    estimate: u128,
    cap: u128,
    pub held: u128,
}

impl Run {
    pub fn flying(&self) -> bool {
        !self.halted && !self.resumed
    }
}

impl Quote {
    pub fn gap(&self) -> u128 {
        self.cap.saturating_sub(self.held)
    }

    pub fn value(&self) -> Value {
        obj(vec![
            ("estimate", text(pay::at_most(self.estimate))),
            ("cap", text(pay::at_most(self.cap))),
            ("held", text(pay::at_least(self.held))),
            ("gap", text(pay::at_most(self.gap()))),
            ("enough", Value::Bool(self.gap() == 0)),
        ])
    }
}

impl Row {
    fn new(what: What, ids: Vec<String>, planned: Option<Planned>) -> Row {
        Row { what, ids, planned, tx: None, state: State::Wait, lamp: None, fees: Fees::fallback() }
    }

    fn shown(&self) -> bool {
        !matches!(self.what, What::Other | What::Works)
    }

    pub fn holds(&self, id: &str) -> bool {
        self.ids.iter().any(|i| i.eq_ignore_ascii_case(id))
    }

    fn value(&self) -> Value {
        let (kind, role, platform, handle) = match &self.what {
            What::Genesis | What::Works | What::Other => ("genesis", None, None, None),
            What::Home => ("home", None, None, None),
            What::Account { platform, handle } => ("account", None, Some(platform.clone()), Some(handle.clone())),
            What::Bind { role, .. } => ("bind", Some(role.clone()), None, None),
        };
        let state = match self.state {
            State::Wait => "wait",
            State::Run => "run",
            State::Done => "done",
            State::Fail => "fail",
        };
        obj(vec![("kind", text(kind)), ("role", maybe(role, text)), ("platform", maybe(platform, text)), ("handle", maybe(handle, text)), ("state", text(state)), ("lamp", maybe(self.lamp, text))])
    }
}

fn what_of(e: &Entry) -> What {
    match (e.kind, face::shape_of(&e.body)) {
        (Kind::Genesis, _) => What::Genesis,
        (Kind::History, _) => What::Works,
        (Kind::Face, Some(face::Shape::Home)) => What::Home,
        _ => match named_in(&e.body) {
            Some(Named::Account { platform, handle }) if e.kind == Kind::Face => What::Account { platform, handle },
            Some(Named::Key { address, role }) if e.kind == Kind::Face => What::Bind { role, address },
            _ => What::Other,
        },
    }
}

fn what_planned(p: &Planned) -> Option<What> {
    Some(match p {
        Planned::Account { platform, handle } => What::Account { platform: platform.clone(), handle: handle.clone() },
        Planned::Bind { consent } => Consent::parse(consent).ok().map(|c| What::Bind { address: hexfmt::encode(&c.address), role: c.role })?,
    })
}

fn entry_of<'a>(who: &'a Who, id: &str) -> Option<&'a Vec<u8>> {
    who.items.iter().find(|b| hexfmt::encode(&book::entry_id(b)).eq_ignore_ascii_case(id))
}

pub(crate) struct Waiting {
    plain: Vec<Entry>,
    faces: Vec<Entry>,
    pub elsewhere: usize,
}

pub(crate) fn waiting(who: &Who, chain: u64) -> Waiting {
    let queued: Vec<&queue::Queued> = who.queue.items.iter().filter(|q| !q.step.in_flight()).collect();
    let places = queue::places_of(&who.items);
    let place = |e: &Entry| places.get(&e.id_hex().to_ascii_lowercase()).copied();
    let mut entries: Vec<Entry> = who.items.iter().filter_map(|b| book::check(b).ok()).filter(|e| queued.iter().any(|q| q.id.eq_ignore_ascii_case(&e.id_hex()) && (q.chain == chain || q.chain == 0))).collect();
    entries.sort_by_key(|e| (e.law, e.seq));
    let before = entries.iter().position(|e| e.kind.goes_alone()).unwrap_or(entries.len());
    entries.truncate(before);
    let (faces, plain): (Vec<Entry>, Vec<Entry>) = entries.into_iter().partition(|e| place(e).is_some_and(|p| p.carried(chain)));
    let plain: Vec<Entry> = plain.into_iter().filter(|e| matches!(e.kind, Kind::Genesis | Kind::History)).collect();
    let faces: Vec<Entry> = faces.into_iter().filter(|e| what_of(e) != What::Other).collect();
    let elsewhere = queued.len() - plain.len() - faces.len();
    Waiting { plain, faces, elsewhere }
}

impl Waiting {
    pub fn works(&self) -> impl Iterator<Item = &Entry> {
        self.plain.iter().filter(|e| e.kind == Kind::History)
    }

    pub fn links(&self) -> impl Iterator<Item = &Entry> {
        self.faces.iter()
    }

    fn batch(&self) -> Vec<String> {
        self.plain.iter().take(TOGETHER).map(Entry::id_hex).collect()
    }

    fn begins(&self) -> bool {
        self.plain.iter().any(|e| e.kind == Kind::Genesis)
    }
}

fn due_rows(who: &Who, chain: u64, road: Road) -> Vec<Row> {
    let waits = waiting(who, chain);
    let mut out = Vec::new();
    if road == Road::Record {
        if waits.works().next().is_some() {
            out.push(Row::new(if waits.begins() { What::Genesis } else { What::Works }, waits.batch(), None));
        }
        return out;
    }
    if waits.begins() {
        out.push(Row::new(What::Genesis, waits.batch(), None));
    }
    let shown = waits.links().map(|e| Row::new(what_of(e), vec![e.id_hex()], None));
    let (homes, faces): (Vec<Row>, Vec<Row>) = shown.partition(|r| r.what == What::Home);
    let opens = homes.is_empty() && !who.plan.0.is_empty() && facegate::last_home(&who.items).is_none();
    out.extend(homes);
    if opens {
        out.push(Row::new(What::Home, Vec::new(), None));
    }
    out.extend(faces);
    out.extend(who.plan.0.iter().filter_map(|p| Some(Row::new(what_planned(p)?, Vec::new(), Some(p.clone())))));
    out
}

pub(crate) fn works_in<'a>(who: &'a Who, rows: &'a [Row]) -> impl Iterator<Item = Entry> + 'a {
    rows.iter().flat_map(|r| &r.ids).filter_map(|id| entry_of(who, id)).filter_map(|b| book::check(b).ok()).filter(|e| e.kind == Kind::History)
}

fn out_rows(who: &Who, chain: u64) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for (txs, on, ids) in who.queue.submitted() {
        if on != chain {
            continue;
        }
        let kinds: Vec<What> = ids.iter().filter_map(|id| entry_of(who, id)).filter_map(|b| book::check(b).ok()).map(|e| what_of(&e)).collect();
        let what = if kinds.contains(&What::Genesis) { What::Genesis } else { kinds.into_iter().next().unwrap_or(What::Other) };
        out.push(Row { tx: txs.last().cloned(), lamp: Some("submitted"), ..Row::new(what, ids, None) });
    }
    out
}

const NO_ONE: [u8; 32] = [0x5a; 32];

fn draft(who: &Who, row: &Row, chain: u64, ahead: u64) -> Option<Vec<u8>> {
    let writer = Writer::of(&who.items).ok()?;
    let body = match &row.planned {
        None => writer.home(chain).ok()?,
        Some(Planned::Account { platform, handle }) => writer.account(platform, handle, None).ok()?,
        Some(Planned::Bind { consent }) => Consent::parse(consent).ok().and_then(|c| writer.key(&c.address, &c.role, &c.sig, None).ok())?,
    };
    let (seq, prev) = book::tip(writer.root(), &who.items).ok()?;
    let author = hexfmt::encode(&zikaron::cryptox::address_of_privkey(&NO_ONE)?);
    let sealed = book::seal::<()>(Law::Two, &author, face::ENTRY_TYPE, seq + ahead, Some(&prev), body, |pre, domain| {
        let (_, digest) = zikaron::entry::presig_and_digest(pre, domain);
        let (r, s, v) = zikaron::cryptox::sign_digest(&NO_ONE, &digest).ok_or(())?;
        Ok(hexfmt::encode(&[&r[..], &s[..], &[v]].concat()))
    });
    match sealed {
        book::Sealed::Done(e) => Some(e.bytes),
        _ => None,
    }
}

fn calldata(who: &Who, row: &Row, chain: u64, ahead: u64) -> Option<Vec<u8>> {
    if row.ids.is_empty() {
        return draft(who, row, chain, ahead).map(|e| pay::carried_calldata(&e));
    }
    match (matches!(row.what, What::Genesis | What::Works | What::Other), row.ids.as_slice()) {
        (false, [id]) => entry_of(who, id).map(|e| pay::carried_calldata(e)),
        _ => queue::Queue::hashes(&row.ids).ok().map(|h| pay::registry_calldata(&h)),
    }
}

fn own_of(q: &queue::Queue) -> Vec<Own> {
    let mut out: Vec<Own> = Vec::new();
    for step in q.items.iter().map(|i| &i.step) {
        let (Some((txs, chain)), Some(nonce)) = (step.awaited(), step.nonce()) else { continue };
        for tx in txs {
            let Some(hash) = hexfmt::decode(&tx).and_then(|b| <[u8; 32]>::try_from(b).ok()) else { continue };
            if !out.iter().any(|o| o.tx == hash) {
                out.push(q.raw_of(&tx).and_then(Own::of_raw).unwrap_or(Own { chain: Some(chain), from: None, nonce, tx: hash }));
            }
        }
    }
    out
}

#[derive(Debug)]
struct Priced {
    each: Vec<(Fees, u128)>,
    held: u128,
}

enum NotPriced {
    Missed(Missed),
    Refused(String),
}

async fn balance(look: &Look, who: [u8; 20]) -> Result<u128, Missed> {
    match look.ask(Question::Balance(who)).await.told {
        Ok(Told::Balance { wei, .. }) => Ok(wei),
        Ok(_) => Err(Missed { apart: false, why: "eth_getBalance".into() }),
        Err(t) => Err(Missed::of(&t)),
    }
}

async fn fees_now(look: &Look) -> Result<(u64, Fees), Missed> {
    match look.ask(Question::Fees).await.told {
        Ok(Told::Fees(f)) => f.base.map(|b| (b, f.fees)).ok_or(Missed { apart: false, why: "baseFeePerGas".into() }),
        Ok(_) => Err(Missed { apart: false, why: "fees".into() }),
        Err(t) => Err(Missed::of(&t)),
    }
}

async fn price(look: &Look, from: [u8; 20], datas: Vec<Vec<u8>>) -> Result<Priced, NotPriced> {
    let (chain, registry) = (look.row().chain, look.row().registry_at());
    let one = |data: Vec<u8>| -> Part<'_, Result<u64, NotPriced>> {
        Box::pin(async move {
            match look.ask(Question::Gas { call: estimate_call(&from, &registry, &data), every: false }).await.told {
                Ok(Told::Gas(n)) => Ok(n),
                Ok(_) => Err(NotPriced::Refused("eth_estimateGas".into())),
                Err(t) if t.code == Code::GasRefused => Err(NotPriced::Refused(words_of(&t))),
                Err(t) => Err(NotPriced::Missed(Missed::of(&t))),
            }
        })
    };
    let gas = all(datas.iter().map(|d| one(d.clone())).collect(), 4);
    let (gas, (fees, held)) = both(gas, both(fees_now(look), balance(look, from))).await;
    let ((base, fees), held) = (fees.map_err(NotPriced::Missed)?, held.map_err(NotPriced::Missed)?);
    let mut out = Priced { each: Vec::new(), held };
    let mut free = false;
    for (gas, data) in gas.into_iter().zip(&datas) {
        let gas = gas?;
        let mut mine = fees.with_estimate(gas);
        if !free {
            match look.ask(Question::DataFee(mine.draft(chain, registry, 0, data).payload())).await.told {
                Ok(Told::DataFee(d)) => {
                    free = d == 0;
                    mine = mine.with_data(d);
                }
                Ok(_) => return Err(NotPriced::Refused("getL1Fee".into())),
                Err(t) => return Err(NotPriced::Missed(Missed::of(&t))),
            }
        }
        out.each.push((mine, Fees { max_fee: base.saturating_add(fees.priority), ..mine }.at_gas(gas)));
    }
    Ok(out)
}

struct Ready {
    checked: Checked,
    registry: bool,
    seat: Option<(bool, [u8; 20], [u8; 20])>,
    base: u64,
    held: u128,
    nonce: Result<u64, String>,
    early: bool,
}

struct Asked {
    root: [u8; 20],
    key: [u8; 20],
    pile: Vec<Vec<u8>>,
    own: Vec<Own>,
    face: bool,
    after: Option<Vec<String>>,
}

async fn seat(look: &Look, root: &[u8; 20]) -> Result<(bool, [u8; 20], [u8; 20]), Missed> {
    if !look.is_the_book().await? {
        return Ok((false, *root, *root));
    }
    let (of, now) = look.in_office(root).await?;
    Ok((true, of, now))
}

async fn next_nonce(look: &Look, from: [u8; 20], own: Vec<Own>) -> Result<Result<u64, String>, Missed> {
    match look.ask(Question::Nonce { from, own }).await.told {
        Ok(Told::Nonce { next, .. }) => Ok(Ok(next)),
        Ok(_) => Ok(Err("eth_getTransactionCount".into())),
        Err(t) => Err(Missed::of(&t)),
    }
}

async fn ready(look: Look, a: Asked) -> Result<Ready, Missed> {
    let seated = async {
        match a.face {
            true => seat(&look, &a.root).await.map(Some),
            false => Ok(None),
        }
    };
    let ((checked, registry), (seated, ((fees, held), nonce))) =
        both(both(look.ledger(&a.pile, &a.key), look.is_the_registry()), both(seated, both(both(fees_now(&look), balance(&look, a.key)), next_nonce(&look, a.key, a.own)))).await;
    let checked = checked?;
    let mut early = false;
    if let Some(after) = a.after.and_then(|ids| ids.iter().filter_map(|id| checked.first.get(&bare(id))).map(|f| f.time).max()) {
        early = true;
        for beat in 0..=FENCE_BEATS {
            if beat > 0 {
                look.asker().rest(FENCE_BEAT_MS).await;
            }
            match look.ask(Question::HeadTimeNow).await.told {
                Ok(Told::Time(t)) if t > after => {
                    early = false;
                    break;
                }
                Ok(_) => {}
                Err(t) => return Err(Missed::of(&t)),
            }
        }
    }
    Ok(Ready { checked, registry: registry?, seat: seated?, base: fees?.0, held: held?, nonce: nonce?, early })
}

struct Landed {
    id: String,
    tx: String,
    block: u64,
}

#[derive(Debug, PartialEq, Eq)]
enum Fate {
    In { tx: String, status: u64, block: u64 },
    Void,
    Refused(String),
}

struct Waited {
    from: [u8; 20],
    nonce: Option<u64>,
    txs: Vec<(String, Option<Vec<u8>>)>,
}

fn hash_of(tx: &str) -> [u8; 32] {
    hexfmt::decode(tx).and_then(|b| b.try_into().ok()).unwrap_or_default()
}

async fn cast(look: &Look, raw: Vec<u8>) -> Result<(), (bool, String)> {
    match look.ask(Question::Send { raw, every: false }).await.told {
        Ok(Told::Sent(Ok(_))) => Ok(()),
        Ok(Told::Sent(Err(u))) => Err((!u.trouble.network() && u.trouble.code != Code::RateLimited, words_of(&u.trouble))),
        Ok(_) => Err((false, "eth_sendRawTransaction".into())),
        Err(t) => Err((false, words_of(&t))),
    }
}

async fn fate(look: Look, w: Waited, fresh: bool) -> Result<Fate, Missed> {
    let mut look = look;
    let mut wait = RECEIPT_WAIT / w.txs.len().max(1) as u32;
    if let Some((_, Some(raw))) = w.txs.last().filter(|_| fresh) {
        match cast(&look, raw.clone()).await {
            Ok(()) => {}
            Err((true, why)) => return Ok(Fate::Refused(why)),
            Err((false, _)) => wait = Duration::ZERO,
        }
    }
    loop {
        let mut unheard: Option<Missed> = None;
        for (tx, _) in &w.txs {
            let q = Question::Receipt { tx: hash_of(tx), wait, beats: RECEIPT_BACKOFF.to_vec() };
            match look.ask(q).await.told {
                Ok(Told::Receipt { read: Confirm::Included { status, block_number }, .. }) => return Ok(Fate::In { tx: tx.clone(), status, block: block_number }),
                Ok(Told::Receipt { read: Confirm::Unreachable(why), .. }) => unheard = Some(Missed { apart: false, why }),
                Ok(_) => {}
                Err(t) => unheard = Some(Missed::of(&t)),
            }
        }
        if let Some(m) = unheard {
            return Err(m);
        }
        wait = RECEIPT_WAIT / w.txs.len().max(1) as u32;
        look = look.anew();
        let mut nobody = true;
        for (tx, _) in &w.txs {
            nobody &= matches!(look.ask(Question::Held(hash_of(tx))).await.told, Ok(Told::Held(zikaron_webread::node::AsHeld::Nobody)));
        }
        if !nobody {
            continue;
        }
        let latest = Value::Arr(vec![nonce_params(&w.from).as_arr().and_then(|a| a.first()).cloned().unwrap_or(Value::Null), Value::Str("latest".into())]);
        let used = match look.ask(Question::Ask { method: "eth_getTransactionCount".into(), params: latest, how: Default::default() }).await.told {
            Ok(Told::Reading(r)) => r.value.as_str().and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok()),
            _ => None,
        };
        if matches!((used, w.nonce), (Some(n), Some(mine)) if n > mine) {
            let mut none = true;
            for (tx, _) in &w.txs {
                none &= matches!(look.ask(Question::Receipt { tx: hash_of(tx), wait: Duration::ZERO, beats: Vec::new() }).await.told, Ok(Told::Receipt { read: Confirm::NotYet, .. }));
            }
            if none {
                return Ok(Fate::Void);
            }
            continue;
        }
        match w.txs.last() {
            Some((_, Some(raw))) => {
                if let Err((_, why)) = cast(&look, raw.clone()).await {
                    return Ok(Fate::Refused(why));
                }
            }
            _ if used.is_some() => return Ok(Fate::Void),
            _ => look.asker().rest(SEAT_BEAT_MS).await,
        }
    }
}

impl Web {
    pub(crate) fn due(&self, road: Road) -> Vec<Row> {
        self.who.as_ref().map(|w| due_rows(w, self.chain(), road)).unwrap_or_default()
    }

    pub(crate) fn nothing_left(&mut self, screen: &'static str) {
        self.set("link-done", "", vec![("rows", Value::Arr(Vec::new())), ("hashes", Value::Arr(Vec::new())), ("sent", int(0u64))]);
        self.go(screen, "link-done");
    }

    pub(crate) fn open_send(&mut self, road: Road) {
        let screen = road.send();
        let out = self.who.as_ref().is_some_and(|w| !out_rows(w, self.chain()).is_empty());
        self.run.take_if(|r| r.halted && !out);
        self.resume();
        if let Some(r) = self.run.as_ref() {
            return self.go(screen, r.road.go());
        }
        let rows = self.due(road);
        if rows.is_empty() {
            return self.go(screen, if road == Road::Link { "link" } else { "home" });
        }
        self.quote = None;
        let mut fields = self.asked_of(road, &rows);
        fields.extend([("fee", Value::Null), ("read", Value::Null)]);
        self.set(screen, "estimating", fields);
        let Some(who) = self.who.as_ref() else { return };
        let chain = self.chain();
        let mut ahead = 0;
        let mut datas = Vec::new();
        for r in &rows {
            let Some(d) = calldata(who, r, chain, ahead) else {
                self.set(screen, "no-estimate", Vec::new());
                return self.refuse(Fault::new("FaultWhatFaceUnwritable"));
            };
            ahead += u64::from(r.ids.is_empty());
            datas.push(d);
        }
        let (root, key, pile) = (who.root, who.office.current, who.items.clone());
        self.look_for(
            "estimate",
            move |look| async move {
                let faces = async {
                    match road {
                        Road::Link => look.faces(&root, &pile).await.map(Some),
                        Road::Record => Ok(None),
                    }
                };
                let (faces, priced) = both(faces, price(&look, key, datas)).await;
                let faces = faces?;
                match priced {
                    Ok(p) => Ok((faces, Ok(p))),
                    Err(NotPriced::Refused(why)) => Ok((faces, Err(why))),
                    Err(NotPriced::Missed(m)) => Err(m),
                }
            },
            move |w, got, read| match got {
                Err(_) => w.set(screen, "no-estimate", vec![("read", read_value(&read))]),
                Ok((faces, priced)) => {
                    w.faces = faces.or(w.faces.take());
                    w.priced(road, rows, priced, read);
                }
            },
        );
    }

    fn asked_of(&self, road: Road, rows: &[Row]) -> Vec<(&'static str, Value)> {
        match road {
            Road::Link => vec![("txs", list(rows, Row::value))],
            Road::Record => vec![
                ("items", self.items_of(rows)),
                ("entries", int(rows.iter().map(|r| r.ids.len()).sum::<usize>())),
                ("genesis", Value::Bool(rows.iter().any(|r| r.what == What::Genesis))),
            ],
        }
    }

    fn items_of(&self, rows: &[Row]) -> Value {
        let Some(who) = self.who.as_ref() else { return Value::Arr(Vec::new()) };
        list(works_in(who, rows), |e| obj(vec![("name", text(record_name(&e))), ("digest", text(digest_of(&e)))]))
    }

    fn priced(&mut self, road: Road, rows: Vec<Row>, priced: Result<Priced, String>, read: Read) {
        let screen = road.send();
        let barred = self.who.as_ref().zip(self.faces.as_ref()).filter(|_| road == Road::Link).and_then(|(who, f)| facegate::ready(who.items.clone(), Ok(f.table.clone()), &hexfmt::encode(&who.office.current)).err());
        let no = |w: &mut Web, f: Fault| {
            w.set(screen, "no-estimate", vec![("read", read_value(&read))]);
            w.refuse_on(screen, f);
        };
        if let Some(b) = barred {
            return no(self, fault_of(&b));
        }
        let p = match priced {
            Ok(p) => p,
            Err(why) => return no(self, Fault::new("FaultWhatNodeRefused").detail(why)),
        };
        let table = self.faces.as_ref().map(|f| f.table.clone());
        let done = |r: &Row| r.planned.as_ref().and_then(named_by).is_some_and(|f| bound(table.as_ref(), &f));
        let mut kept: Vec<Row> = Vec::new();
        let mut gone: Vec<Planned> = Vec::new();
        let mut estimate = 0;
        for (mut r, (fees, now)) in rows.into_iter().zip(&p.each) {
            match done(&r) {
                true => gone.extend(r.planned),
                false => {
                    r.fees = *fees;
                    estimate += now;
                    kept.push(r);
                }
            }
        }
        if !gone.is_empty() {
            self.aside(move |w| {
                w.unplan(&gone);
                Go::Save(Box::new(|w, took| {
                    if !took {
                        w.back();
                    }
                    Go::Done
                }))
            });
        }
        if kept.is_empty() {
            return self.nothing_left(screen);
        }
        let quote = Quote { road, cap: kept.iter().map(|r| r.fees.cap_wei()).sum(), estimate, held: p.held, rows: kept };
        let mut fields = self.asked_of(road, &quote.rows);
        fields.extend([("fee", quote.value()), ("read", read_value(&read))]);
        self.set(screen, "", fields);
        self.quote = Some(quote);
    }

    fn unplan(&mut self, gone: &[Planned]) {
        let shelf = self.shelf.clone();
        if let Some(who) = self.who.as_mut() {
            let left = Plan(who.plan.0.iter().filter(|p| !gone.contains(p)).cloned().collect());
            if who.plan_for(&shelf, left).is_err() {
                self.back();
            }
        }
    }

    pub(crate) fn act_send(&mut self, road: Road, name: &str) -> bool {
        match (name, self.at(road.send())) {
            ("refresh", "no-estimate") => self.open_send(road),
            ("SendBatch", "") => {
                let Some(q) = self.quote.as_ref().filter(|q| q.road == road) else { return false };
                let short = q.gap() > 0;
                let rows = q.rows.clone();
                if let Err(f) = self.may_send() {
                    self.refuse(f);
                } else if short {
                    self.go(road.send(), "fund");
                } else {
                    self.begin(road, rows, false);
                    self.go(road.send(), road.go());
                }
            }
            _ => return false,
        }
        true
    }

    fn begin(&mut self, road: Road, rows: Vec<Row>, resumed: bool) {
        self.serial += 1;
        self.run = Some(Run { road, id: self.serial, rows, resumed, halted: false, fault: None });
        self.advance();
    }

    pub(crate) fn resume(&mut self) {
        if self.run.is_some() || !self.unlocked() {
            return;
        }
        let Some(who) = self.who.as_ref().filter(|w| w.checked()) else { return };
        let mut rows = out_rows(who, self.chain());
        if rows.is_empty() {
            return;
        }
        let works = works_in(who, &rows).next().is_some();
        if works {
            rows.retain(|r| !r.shown() || r.what == What::Genesis);
        }
        self.begin(if works { Road::Record } else { Road::Link }, rows, true);
    }

    pub(crate) fn sending(&self, id: &str) -> Option<Road> {
        self.run.as_ref().filter(|r| r.rows.iter().any(|x| x.holds(id))).map(|r| r.road)
    }

    pub(crate) fn open_go(&mut self, road: Road) {
        self.resume();
        let screen = road.go();
        match self.run.as_ref() {
            Some(r) if r.road != road => {
                let to = r.road.go();
                self.go(screen, to);
            }
            Some(r) => {
                if let Some(f) = r.fault.clone() {
                    self.refuse_on(screen, f);
                }
            }
            None if ["link-done", "record-kit"].contains(&self.at(screen)) => {}
            None => {
                let to = match (self.may_write(), self.due(road).is_empty()) {
                    (Err(_), _) => "import-check",
                    (_, true) if road == Road::Record => "home",
                    (_, true) => "link",
                    _ => road.send(),
                };
                self.go(screen, to);
            }
        }
    }

    pub(crate) fn act_go(&mut self, road: Road, name: &str) -> bool {
        let again = match (name, self.at(road.go())) {
            ("refresh", "read-late" | "no-node") => true,
            ("SendBatch", "refused" | "reverted") => match self.may_send() {
                Ok(()) => true,
                Err(f) => {
                    self.refuse(f);
                    return true;
                }
            },
            _ => false,
        };
        let Some(run) = self.run.as_mut().filter(|r| again && r.halted && r.road == road) else { return false };
        (run.halted, run.fault) = (false, None);
        for r in run.rows.iter_mut().filter(|r| r.state == State::Fail) {
            (r.state, r.lamp) = (State::Wait, None);
        }
        self.advance();
        true
    }

    fn draw(&mut self, sub: &str, detail: Option<String>) {
        let Some(run) = self.run.as_ref() else { return };
        let screen = run.road.go();
        let detail = ("detail", maybe(detail, text));
        let fields = match run.road {
            Road::Record => {
                let at = match run.rows.iter().find(|r| r.state != State::Done) {
                    Some(r) if r.lamp == Some("submitted") => "wait",
                    Some(_) => "sign",
                    None => "confirm",
                };
                vec![("items", self.items_of(&run.rows)), ("at", text(at)), detail]
            }
            Road::Link => {
                let shown: Vec<&Row> = run.rows.iter().filter(|r| r.shown()).collect();
                let sent = shown.iter().filter(|r| r.state == State::Done || r.lamp == Some("seating")).count();
                vec![
                    ("rows", list(shown.iter(), |r| r.value())),
                    ("sent", int(sent as u64)),
                    ("total", int(shown.len() as u64)),
                    ("readTo", maybe(self.faces.as_ref().map(|f| f.moment), int)),
                    detail,
                ]
            }
        };
        self.set(screen, sub, fields);
    }

    fn going(&self) -> &'static str {
        self.run.as_ref().map_or(Road::Link, |r| r.road).go()
    }

    fn halt(&mut self, i: usize, sub: &str, detail: Option<String>, f: Option<Fault>) {
        let screen = self.going();
        let Some(run) = self.run.as_mut() else { return };
        (run.halted, run.fault) = (true, f.clone());
        if let Some(r) = run.rows.get_mut(i).filter(|_| sub == "refused" || sub == "reverted") {
            r.state = State::Fail;
            r.lamp = Some(if sub == "refused" { "refused" } else { "reverted" });
        }
        self.draw(sub, detail);
        if let Some(f) = f {
            self.refuse_on(screen, f);
        }
    }

    fn not_kept(&mut self, i: usize) -> Go {
        self.back();
        self.halt(i, "refused", None, Some(Fault::new("WNotStored").next("WNotStoredNext")));
        Go::Done
    }

    fn row(&mut self, i: usize) -> Option<&mut Row> {
        self.run.as_mut()?.rows.get_mut(i)
    }

    fn on_run(&mut self, w: impl FnOnce(&mut Web) -> Go + 'static) {
        let Some(id) = self.run.as_ref().map(|r| r.id) else { return };
        self.aside(move |web| match web.run.as_ref().is_some_and(|r| r.id == id) && web.unlocked() {
            true => w(web),
            false => Go::Done,
        });
    }

    fn requote(&mut self) {
        let Some(road) = self.run.take().map(|r| r.road) else { return };
        self.go(road.go(), road.send());
    }

    fn advance(&mut self) {
        let chain = self.chain();
        let Some(i) = self.run.as_ref().map(|r| r.rows.iter().position(|r| r.state != State::Done)) else { return };
        let Some(i) = i else { return self.finish() };
        let Some(row) = self.row(i) else { return };
        row.state = State::Run;
        let (ids, seating) = (row.ids.clone(), row.lamp == Some("seating"));
        let step = ids.first().and_then(|id| self.who.as_ref().and_then(|w| w.queue.step_on(id, chain).cloned()));
        if step.as_ref().is_some_and(Step::in_flight) {
            if let Some(r) = self.row(i) {
                r.lamp = Some("submitted");
            }
        }
        self.draw("", None);
        match (seating, ids.is_empty(), step) {
            (true, _, _) => self.read_home(i),
            (_, true, _) => self.on_run(move |w| w.write_row(i)),
            (_, _, None) => self.on_run(move |w| w.landed(i)),
            (_, _, Some(s)) if s.in_flight() => self.wait_for(i, false),
            _ => self.prepare(i),
        }
    }

    fn finish(&mut self) {
        let Some(run) = self.run.take() else { return };
        if run.road == Road::Record {
            let last = self.who.as_ref().and_then(|w| works_in(w, &run.rows).last()).map(|e| e.id_hex());
            self.kit_of = last.or(self.kit_of.take());
            self.quote = None;
            return self.go("record-go", "record-kit");
        }
        let rows: Vec<&Row> = run.rows.iter().filter(|r| r.shown() && r.tx.is_some()).collect();
        if run.resumed && !self.due(Road::Link).is_empty() {
            return self.go("link-go", "link-send");
        }
        self.set("link-done", "", vec![("rows", list(rows.iter(), |r| r.value())), ("hashes", list(rows.iter().filter_map(|r| r.tx.clone()), text)), ("sent", int(rows.len() as u64))]);
        self.go("link-go", "link-done");
        self.quote = None;
    }

    fn landed(&mut self, i: usize) -> Go {
        let Some(row) = self.row(i) else { return Go::Done };
        if row.what == What::Home && row.lamp != Some("seating") {
            row.lamp = Some("seating");
        } else {
            (row.state, row.lamp) = (State::Done, None);
        }
        self.advance();
        Go::Done
    }

    fn write_row(&mut self, i: usize) -> Go {
        let chain = self.chain();
        let (shelf, now) = (self.shelf.clone(), self.secs());
        let Some((what, planned)) = self.row(i).map(|r| (r.what.clone(), r.planned.clone())) else { return Go::Done };
        let (Some(who), Some(table)) = (self.who.as_mut(), self.faces.as_ref().map(|f| f.table.clone())) else {
            self.requote();
            return Go::Done;
        };
        let queued: Vec<String> = who.queue.items.iter().filter(|q| !q.step.in_flight()).map(|q| q.id.clone()).collect();
        let body = facegate::ready(who.items.clone(), Ok(table), &hexfmt::encode(&who.office.current)).map(|r| r.with_sent(who.queue.sent_ids()).with_queued(queued)).and_then(|r| match (&what, &planned) {
            (What::Account { platform, handle }, _) => r.account(platform, handle, ""),
            (_, Some(Planned::Bind { consent })) => match Consent::parse(consent) {
                Ok(c) => r.holding(c).and_then(|c| r.key(&c, "")),
                Err(_) => Err(Barred::Consent("FORM".into())),
            },
            _ => r.opening(chain, &[chain]),
        });
        let gone: Vec<Planned> = planned.into_iter().collect();
        let made = match body {
            Ok(b) => who.write(&shelf, face::ENTRY_TYPE, b, now).map(Some),
            Err(Barred::Waiting { entry, .. }) => Ok(Some(entry)),
            Err(Barred::Row(_)) => Ok(None),
            Err(Barred::HomeUnread { entry, .. }) => {
                if let Some(run) = self.run.as_mut() {
                    run.rows.insert(i, Row { lamp: Some("seating"), ..Row::new(What::Home, vec![entry], None) });
                }
                self.advance();
                return Go::Done;
            }
            Err(b) => {
                self.halt(i, "refused", Some(b.detail()), Some(fault_of(&b)));
                return Go::Done;
            }
        };
        let id = match made {
            Ok(id) => id,
            Err(t) => {
                self.back();
                self.halt(i, "refused", None, Some(t.into()));
                return Go::Done;
            }
        };
        self.unplan(&gone);
        Go::Save(Box::new(move |w, took| {
            if !took {
                return w.not_kept(i);
            }
            if let Some(run) = w.run.as_mut() {
                match id {
                    Some(id) => run.rows[i].ids = vec![id],
                    None => {
                        run.rows.remove(i);
                    }
                }
            }
            w.advance();
            Go::Done
        }))
    }

    fn prepare(&mut self, i: usize) {
        let Some(ids) = self.row(i).map(|r| r.ids.clone()) else { return };
        let Some(who) = self.who.as_ref() else { return };
        let places = queue::places_of(&who.items);
        let mine: Vec<queue::Place> = ids.iter().filter_map(|id| places.get(&id.to_ascii_lowercase()).copied()).collect();
        let first = mine.iter().map(|p| (p.law, p.seq)).min();
        let before = || places.iter().filter(|(_, p)| first.is_none_or(|f| (p.law, p.seq) < f)).map(|(id, _)| id.clone()).collect();
        let a = Asked {
            root: who.root,
            key: who.office.current,
            pile: who.items.clone(),
            own: own_of(&who.queue),
            face: mine.iter().any(|p| p.carried_on.is_some()),
            after: queue::at_boundary(&ids, &places).then(before),
        };
        self.look_for(
            "run",
            move |look| ready(look, a),
            move |w, got, _| match got {
                Err(m) => w.halt(i, "no-node", Some(m.why), None),
                Ok(r) => w.on_run(move |w| w.sign_row(i, r)),
            },
        );
    }

    fn sign_row(&mut self, i: usize, r: Ready) -> Go {
        let chain = self.chain();
        let shelf = self.shelf.clone();
        let Some((ids, fees)) = self.row(i).map(|r| (r.ids.clone(), r.fees)) else { return Go::Done };
        if !r.checked.missing.is_empty() {
            let screen = self.going();
            self.run = None;
            return self.behind(screen, &r.checked);
        }
        if let Err(f) = self.may_send() {
            self.halt(i, "refused", None, Some(f));
            return Go::Done;
        }
        let there: Vec<Landed> = ids.iter().filter_map(|id| r.checked.first.get(&bare(id)).map(|f| Landed { id: id.clone(), tx: f.tx.clone(), block: f.block })).collect();
        if !there.is_empty() {
            return self.keep_landed(i, there);
        }
        let Some(who) = self.who.as_ref() else { return Go::Done };
        let (root, key) = (who.root, who.office.current);
        let refused = match (&r.seat, r.registry, r.early) {
            (_, false, _) => Some(Fault::new("FaultWhatRegistryCode")),
            (Some((false, ..)), _, _) => Some(Fault::new("FaultWhatBookCode")),
            (Some((_, of, now)), _, _) if *of != root || *now != key => Some(Fault::new("FaultWhatOfficeElsewhere")),
            (_, _, true) => Some(Fault::new("FaultWhatTooEarly")),
            _ => None,
        };
        if let Some(f) = refused {
            self.halt(i, "refused", None, Some(f));
            return Go::Done;
        }
        if r.base > fees.max_fee || r.held < fees.cap_wei() {
            self.requote();
            return Go::Done;
        }
        let nonce = match r.nonce {
            Ok(n) => n,
            Err(why) => {
                self.halt(i, "no-node", Some(why), None);
                return Go::Done;
            }
        };
        let row = self.row(i).cloned();
        let Some((who, row)) = self.who.as_mut().zip(row) else { return Go::Done };
        let to = self.site.as_ref().and_then(|s| s.row()).map(|r| r.registry_at()).unwrap_or_default();
        let signed = who.key(&shelf).and_then(|k| {
            let data = calldata(who, &row, chain, 0).ok_or_else(|| zikaron_vault::Trouble::new(zikaron_vault::Code::Ledger, "calldata"))?;
            let tx = zikaron_webread::send::Unsigned { nonce, ..fees.draft(chain, to, 0, &data) };
            k.sign_tx(&tx).ok_or_else(|| zikaron_vault::Trouble::new(zikaron_vault::Code::KeyMalformed, ""))
        });
        let kept = signed.and_then(|(raw, hash)| {
            let tx = hexfmt::encode(&hash);
            who.queue.mark_on(&ids, chain, Step::Submitted { tx: tx.clone(), chain, nonce: Some(nonce) });
            who.queue.keep_raw(&tx, &raw);
            who.put_queue(&shelf).map(|()| tx)
        });
        match kept {
            Err(t) => {
                self.back();
                self.halt(i, "refused", None, Some(t.into()));
                Go::Done
            }
            Ok(tx) => Go::Save(Box::new(move |w, took| {
                if !took {
                    return w.not_kept(i);
                }
                if let Some(r) = w.row(i) {
                    r.tx = Some(tx);
                    r.lamp = Some("submitted");
                }
                w.draw("", None);
                w.wait_for(i, true);
                Go::Done
            })),
        }
    }

    fn wait_for(&mut self, i: usize, fresh: bool) {
        let chain = self.chain();
        let Some(ids) = self.row(i).map(|r| r.ids.clone()) else { return };
        let Some(who) = self.who.as_ref() else { return };
        let Some((step, (txs, _))) = ids.first().and_then(|id| who.queue.step_on(id, chain)).and_then(|s| Some((s.clone(), s.awaited()?))) else { return };
        let waited = Waited { from: who.office.current, nonce: step.nonce(), txs: txs.iter().map(|t| (t.clone(), who.queue.raw_of(t).map(<[u8]>::to_vec))).collect() };
        self.look_for(
            "run",
            move |look| fate(look, waited, fresh),
            move |w, got, _| match got {
                Err(m) => w.halt(i, "no-node", Some(m.why), None),
                Ok(f) => w.on_run(move |w| w.settle_row(i, ids, txs, f)),
            },
        );
    }

    fn settle_row(&mut self, i: usize, ids: Vec<String>, txs: Vec<String>, f: Fate) -> Go {
        let chain = self.chain();
        let shelf = self.shelf.clone();
        let (sub, step, why) = match f {
            Fate::In { tx, status: 1, block } => return self.keep_landed(i, ids.into_iter().map(|id| Landed { id, tx: tx.clone(), block }).collect()),
            Fate::In { tx, .. } => ("reverted", Step::Reverted { tx, chain }, None),
            Fate::Refused(why) => ("refused", Step::Refused { said: "NODE_REFUSED".into() }, Some(why)),
            Fate::Void => ("refused", Step::Queued, Some("NONCE_USED".to_string())),
        };
        let Some(who) = self.who.as_mut() else { return Go::Done };
        who.queue.moved_by(&ids, &txs, chain, step);
        if who.put_queue(&shelf).is_err() {
            return self.not_kept(i);
        }
        Go::Save(Box::new(move |w, took| {
            if !took {
                return w.not_kept(i);
            }
            if let Some(r) = w.row(i) {
                r.tx = None;
            }
            w.halt(i, sub, why, None);
            Go::Done
        }))
    }

    fn keep_landed(&mut self, i: usize, there: Vec<Landed>) -> Go {
        let chain = self.chain();
        let shelf = self.shelf.clone();
        let Some(who) = self.who.as_mut() else { return Go::Done };
        for l in &there {
            who.queue.included_out(std::slice::from_ref(&l.id), &l.tx, chain, l.block);
        }
        if who.put_queue(&shelf).is_err() {
            return self.not_kept(i);
        }
        Go::Save(Box::new(move |w, took| {
            if !took {
                w.back();
                w.halt(i, "no-node", None, Some(Fault::new("WNotStored").next("WNotStoredNext")));
                return Go::Done;
            }
            let Some(r) = w.row(i) else { return Go::Done };
            if r.ids.iter().all(|id| there.iter().any(|l| l.id == *id)) {
                r.tx = there.last().map(|l| l.tx.clone());
                return w.landed(i);
            }
            r.ids.retain(|id| !there.iter().any(|l| l.id == *id));
            w.advance();
            Go::Done
        }))
    }

    fn read_home(&mut self, i: usize) {
        let chain = self.chain();
        let Some((root, pile)) = self.who.as_ref().map(|w| (w.root, w.items.clone())) else { return };
        let Some(entry) = facegate::last_home_entry(&pile).map(|(id, _)| id) else { return };
        self.look_for(
            "run",
            move |look| async move {
                let until = look.asker().now() + SEAT_WAIT_MS;
                let mut look = look;
                loop {
                    let got = look.faces(&root, &pile).await;
                    let there = got.as_ref().is_ok_and(|f| f.table.home == Some(chain) && facegate::read_in(&f.table, &entry));
                    if there || look.asker().now() >= until {
                        return got.map(|f| (f, there));
                    }
                    look.asker().rest(SEAT_BEAT_MS).await;
                    look = look.anew();
                }
            },
            move |w, got, _| match got {
                Err(m) => w.halt(i, "no-node", Some(m.why), None),
                Ok((f, there)) => {
                    w.faces = Some(f);
                    match there {
                        true => w.on_run(move |w| w.landed(i)),
                        false => w.halt(i, "read-late", None, None),
                    }
                }
            },
        );
    }

    pub(crate) fn behind(&mut self, screen: &'static str, c: &Checked) -> Go {
        let shelf = self.shelf.clone();
        let Some(who) = self.who.as_mut() else { return Go::Done };
        if who.mark_as(&shelf, Some(unfetched::State::lacking(&c.missing))).is_err() {
            self.back();
        }
        Go::Save(Box::new(move |w, took| {
            if !took {
                w.back();
            }
            w.go(screen, "import-check");
            Go::Done
        }))
    }

    pub(crate) fn open_fund(&mut self) {
        if matches!(self.at("fund"), "asking" | "sent" | "checking") && self.quote.is_some() {
            return;
        }
        let Some(q) = self.quote.as_ref() else { return self.go("fund", "home") };
        let (id, name) = (self.chain(), self.site.as_ref().map(|s| s.chain_name.clone()).unwrap_or_default());
        let address = self.who.as_ref().map(|w| hexfmt::encode(&w.office.current)).unwrap_or_default();
        let fields = vec![("address", text(address)), ("held", text(pay::at_least(q.held))), ("gap", text(pay::at_most(q.gap()))), ("wei", text(format!("0x{:x}", q.gap()))), ("chain", obj(vec![("id", int(id)), ("name", text(name))])), ("detail", Value::Null)];
        self.set("fund", "", fields);
    }

    pub(crate) fn act_fund(&mut self, name: &str, args: &W) -> bool {
        match (name, self.at("fund")) {
            ("fund-wallet", "" | "refused" | "not-seen") => self.set("fund", "asking", vec![("detail", Value::Null)]),
            ("wallet-refused", "asking") => {
                let detail = args.member("detail").and_then(W::as_str).map(str::to_string);
                self.set("fund", "refused", vec![("detail", maybe(detail, text))]);
            }
            ("wallet-confirmed", "asking") => {
                self.set("fund", "sent", Vec::new());
                let tx = args.member("hash").and_then(W::as_str).and_then(hexfmt::decode).and_then(|b| <[u8; 32]>::try_from(b).ok());
                self.read_balance(tx);
            }
            ("ReadChain", "" | "refused" | "not-seen") => {
                self.set("fund", "checking", vec![("detail", Value::Null)]);
                self.read_balance(None);
            }
            _ => return false,
        }
        true
    }

    fn read_balance(&mut self, after: Option<[u8; 32]>) {
        let Some(from) = self.who.as_ref().map(|w| w.office.current) else { return };
        self.look_for(
            "fund",
            move |look| async move {
                if let Some(tx) = after {
                    look.ask(Question::Receipt { tx, wait: TRANSFER_WAIT, beats: RECEIPT_BACKOFF.to_vec() }).await;
                }
                balance(&look, from).await
            },
            |w, got, _| match (got, w.quote.as_mut()) {
                (Ok(held), Some(q)) => {
                    q.held = held;
                    let (sub, held, gap, wei) = (if q.gap() == 0 { "arrived" } else { "not-seen" }, pay::at_least(held), pay::at_most(q.gap()), format!("0x{:x}", q.gap()));
                    w.set("fund", sub, vec![("held", text(held)), ("gap", text(gap)), ("wei", text(wei))]);
                }
                (Err(m), _) => {
                    w.set("fund", "not-seen", Vec::new());
                    w.refuse_on("fund", Fault::new(if m.apart { "FaultWhatDisagree" } else { "FaultWhatUnreachable" }).detail(m.why));
                }
                _ => w.go("fund", "home"),
            },
        );
    }
}

fn fault_of(b: &Barred) -> Fault {
    let what = match b {
        Barred::Sealed { .. } => "FaultWhatFaceSealed",
        Barred::Rotating { .. } => "FaultWhatFaceRotating",
        Barred::Consent(why) if why == "ROOT" => "FaceSayConsentRoot",
        Barred::Consent(_) => "FaceSayConsentSigner",
        Barred::Unread(_) => "FaultWhatFaceUnread",
        Barred::NoHome { .. } => "FaultWhatFaceNoHome",
        Barred::HomeUnread { .. } => "FaultWhatFaceHomeUnread",
        Barred::HomeChain { .. } => "FaultWhatFaceHomeChain",
        _ => "FaultWhatFaceUnwritable",
    };
    Fault::new(what).detail(b.detail())
}
