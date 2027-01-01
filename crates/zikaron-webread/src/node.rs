use crate::endpoints::{self, distinct_places, place_of};
use crate::judge::{self, FactTables, Missing, NoReading, Rule};
use crate::machine::{until_enough, Came, Local, To, MAX_ANSWER, TRANSPORT};
use crate::page::{Asked, Ctx, Gate, Said as Told};
use crate::patience::{self, asked_again, lacks_the_method, Class, AGAIN_AFTER, CHAIN_ID};
use crate::rpc::{self, Broke, Trouble as Raw, BROADCAST, GET_LOGS};
use crate::said::Refusal;
use crate::send::{Fees, ONE_ASK};
use crate::trouble::{Code, Trouble, Why};
use crate::wire::{self, W};
use std::time::Duration;
use zikaron::json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct How {
    pub tables: FactTables,
    pub named: Option<&'static [&'static str]>,
    pub within: Option<Duration>,
    pub every: bool,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub value: Value,
    pub sources: Vec<usize>,
    pub single_source: bool,
    pub unanswered: Vec<Why>,
    pub differed: Vec<Why>,
}

type Came1 = (String, Result<W, Missing>);

#[derive(Clone)]
pub(crate) struct Node<'a> {
    cx: &'a Ctx,
    pub(crate) at: String,
    pub(crate) place: String,
    to: To,
    capped: bool,
    within: Option<Duration>,
}

fn capped(method: &str) -> bool {
    method != BROADCAST && method != GET_LOGS && method != "eth_getTransactionReceipt"
}

fn bounded(within: Option<Duration>) -> Duration {
    within.filter(|d| !d.is_zero()).map_or(TRANSPORT, |d| d.min(TRANSPORT))
}

impl<'a> Node<'a> {
    pub(crate) fn at(cx: &'a Ctx, url: &str) -> Node<'a> {
        Node { cx, at: url.to_string(), place: place_of(url), to: To::Node, capped: false, within: None }
    }

    pub(crate) fn index(cx: &'a Ctx, url: &str) -> Node<'a> {
        Node { to: To::Index, ..Node::at(cx, url) }
    }

    pub(crate) fn one_ask(self) -> Node<'a> {
        Node { capped: true, ..self }
    }

    fn open(cx: &'a Ctx, url: &str, how: &How) -> Option<Node<'a>> {
        crate::address::parse(url)?;
        Some(Node { within: how.within, ..Node::at(cx, url) })
    }

    pub(crate) fn name(&self) -> String {
        crate::address::sayable(&self.at)
    }

    pub(crate) async fn raw(&self, method: &str, params: &Value, within: Option<Duration>) -> Result<W, Raw> {
        let within = bounded(within);
        let ticket = self.cx.ticket();
        match self.cx.port.post(ticket, self.to, &self.at, method, params, within).await {
            Came::Answer { body, .. } if body.len() > MAX_ANSWER => Err(rpc::overlong(&self.at, MAX_ANSWER)),
            Came::Answer { status, body } => rpc::read_answer(&self.at, ticket, status, &body),
            Came::Late => Err(rpc::late(&self.at, within)),
            Came::Cut(said) => Err(Raw::Transport(Broke::Said(format!("{}: {said}", self.name())))),
        }
    }

    async fn on_chain(&self, method: &str, params: &Value, within: Option<Duration>) -> Result<W, Raw> {
        if method == CHAIN_ID {
            return self.raw(method, params, within).await;
        }
        let began = self.cx.port.now();
        self.chain_heard(within).await?;
        let took = Duration::from_millis(self.cx.port.now() - began);
        self.raw(method, params, within.map(|d| d.saturating_sub(took))).await
    }

    async fn chain_heard(&self, within: Option<Duration>) -> Result<(), Raw> {
        let Some(chains) = self.cx.page(|p| p.unheard.get(&self.at).cloned()) else { return Ok(()) };
        for chain in chains {
            let known = self.cx.page(|p| p.serves.get(&(self.place.clone(), chain)).copied());
            let serves = match known {
                Some(serves) => serves,
                None => {
                    if let Some(t) = self.cx.memory(|m| m.unnamed(&self.place)) {
                        return Err(t);
                    }
                    let said = self.raw(CHAIN_ID, &Value::Arr(Vec::new()), within).await;
                    self.cx.memory(|m| m.chain_asked(&self.place, &said));
                    match chain_named(&said) {
                        Named::Chain(serves) => {
                            self.cx.page(|p| p.serves.insert((self.place.clone(), chain), serves));
                            serves
                        }
                        Named::None => continue,
                        Named::Unheard => return said.map(|_| ()),
                    }
                }
            };
            if crate::scan::serves_another(Some(serves), chain).is_some() {
                return Err(Raw::Transport(Broke::OtherChain { node: self.name(), serves, chain }));
            }
        }
        self.cx.page(|p| p.unheard.remove(&self.at));
        Ok(())
    }

    pub(crate) async fn call(&self, method: &str, params: &Value, within: Option<Duration>) -> Result<W, Raw> {
        let within = if self.capped && capped(method) { Some(within.map_or(ONE_ASK, |d| d.min(ONE_ASK))) } else { within };
        let within = self.within.or(within);
        if method == BROADCAST {
            let tx = crate::action::asked_raw(params);
            let head = self.cx.memory(|m| m.head_of(&self.at));
            let got = self.on_chain(method, params, within).await;
            self.cx.memory(|m| m.sent_on(tx.as_ref(), head));
            return got;
        }
        if let Some(w) = self.cx.memory(|m| m.answered(&self.at, method, params)) {
            return Ok(w);
        }
        let probe = match self.cx.gate(&self.place, method) {
            Gate::Rests(t) => return Err(t),
            Gate::Probe => true,
            Gate::Open => false,
        };
        let got = self.on_chain(method, params, within).await;
        self.cx.heard(&self.place, method, params, &got, probe);
        if let Ok(w) = &got {
            self.cx.memory(|m| m.note(&self.at, method, params, w));
        }
        got
    }

    pub(crate) async fn ask(&self, method: &str, params: &Value) -> Result<W, Raw> {
        if method == BROADCAST {
            return self.call(method, params, None).await;
        }
        if method != CHAIN_ID {
            return self.asked(method, params).await;
        }
        if let Some(t) = self.cx.memory(|m| m.unnamed(&self.place)) {
            return Err(t);
        }
        let said = self.asked(method, params).await;
        self.cx.memory(|m| m.chain_asked(&self.place, &said));
        said
    }

    async fn asked(&self, method: &str, params: &Value) -> Result<W, Raw> {
        let mut taken: Vec<(Class, usize)> = Vec::new();
        loop {
            let t = match self.call(method, params, None).await {
                Ok(w) => return Ok(w),
                Err(t) => t,
            };
            if method != CHAIN_ID && self.cx.memory(|m| m.unnamed(&self.place)).is_some() {
                return Err(t);
            }
            let c = patience::class_of(&t);
            if c == Class::RateLimited && self.cx.resting(&self.place, method) {
                return Err(t);
            }
            let n = taken.iter().filter(|(k, _)| *k == c).map(|(_, n)| *n).next().unwrap_or(0);
            let Some(pause) = patience::TABLE.iter().find(|(k, _)| *k == c).and_then(|(_, p)| p.get(n)) else {
                if c == Class::RateLimited {
                    self.cx.rest(&self.place, method, &t);
                }
                return Err(t);
            };
            self.cx.port.sleep(*pause).await;
            match taken.iter_mut().find(|(k, _)| *k == c) {
                Some((_, m)) => *m += 1,
                None => taken.push((c, 1)),
            }
        }
    }

    pub(crate) async fn ask_again_once(&self, method: &str, params: &Value) -> Result<W, Raw> {
        match self.ask(method, params).await {
            Err(t) if asked_again(method, &t) && method != BROADCAST => {
                self.cx.port.sleep(AGAIN_AFTER).await;
                self.ask(method, params).await
            }
            got => got,
        }
    }

    pub(crate) async fn head(&self) -> Result<u64, Raw> {
        let w = self.ask("eth_blockNumber", &none()).await?;
        crate::action::height(&w).ok_or_else(|| Raw::Transport(Broke::Unread { method: "eth_blockNumber".into() }))
    }
}

pub(crate) fn none() -> Value {
    Value::Arr(Vec::new())
}

pub(crate) async fn after_a_beat(cx: &Ctx, pause: Duration) {
    cx.port.sleep(pause).await;
    cx.memory(|m| m.new_head());
}

pub fn wei(hex: &str) -> Option<u128> {
    let bare = hex.strip_prefix("0x")?;
    if bare.is_empty() || bare.len() > 32 || !bare.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u128::from_str_radix(bare, 16).ok()
}

pub(crate) fn sayable_all(urls: &[String]) -> String {
    urls.iter().map(|u| crate::address::sayable(u)).collect::<Vec<_>>().join(" ")
}

fn node_why(url: &str, t: &Raw) -> Why {
    Why::Node { node: crate::address::sayable(url), trouble: t.clone() }
}

fn address_said(url: &str) -> Why {
    use crate::address::NotAnAddress;
    let node = crate::address::sayable(url);
    match crate::address::read_address(url) {
        Ok(_) => Why::Text(String::new()),
        Err(NotAnAddress::Scheme) => Why::Scheme { node },
        Err(NotAnAddress::Port) => Why::Port { node },
        Err(_) => Why::NotAddress { node },
    }
}

fn no_address_reads(said: Vec<Why>) -> Trouble {
    Trouble::new(Code::SettingsShape, Why::Each(said))
}

pub fn code_of(t: &Raw) -> Code {
    if let Some(r) = crate::said::refusal(t) {
        return match r {
            Refusal::Funds => Code::InsufficientFunds,
            Refusal::NonceUsed => Code::NonceUsed,
            Refusal::Pending => Code::AlreadyPending,
            Refusal::Underpriced => Code::Underpriced,
            Refusal::GasTooLow => Code::GasTooLow,
            Refusal::Reverted => Code::ContractRefused,
            Refusal::RateLimited => Code::RateLimited,
            Refusal::NoMethod => Code::MethodMissing,
            Refusal::Auth => Code::NodeAuth,
            Refusal::WrongChain => Code::WrongChain,
            Refusal::Coded(_) | Refusal::Other(_) => Code::NodeRefused,
        };
    }
    match t {
        Raw::Transport(Broke::Late { .. }) => Code::NodeTimeout,
        Raw::Transport(Broke::Overlong { .. }) => Code::AnswerTooLong,
        Raw::Transport(Broke::NotJson) => Code::AnswerNotJson,
        Raw::Transport(Broke::Shapeless { .. }) => Code::ChainShape,
        _ => Code::Unreachable,
    }
}

pub(crate) fn said_trouble(url: &str, t: &Raw) -> Trouble {
    Trouble::new(code_of(t), node_why(url, t))
}

fn none_answered(first: Option<Trouble>, shapeless: bool, refused: Vec<Why>) -> Trouble {
    match first {
        Some(t) => t.retold(Why::Each(refused)),
        None => Trouble::new(if shapeless { Code::ChainShape } else { Code::Unreachable }, Why::Each(refused)),
    }
}

fn shapeless(m: &Missing, call: bool) -> bool {
    matches!(m, Missing::Unreadable(text) if call || text != "null")
}

fn passes_over(method: &str, t: &Raw) -> bool {
    match t {
        Raw::Transport(_) => true,
        Raw::Node(_) => !lacks_the_method(method, t) && !patience::answers_the_question(t) && !patience::refuses_the_question(t) && !crate::said::block_not_there(t),
    }
}

fn missing_said(url: &str, m: &Missing) -> Why {
    match m {
        Missing::Trouble(t) => node_why(url, t),
        Missing::Unreadable(_) => Why::Unreadable { node: crate::address::sayable(url) },
    }
}

fn silent_now(cx: &Ctx, url: &str) -> Option<Raw> {
    let place = place_of(url);
    cx.memory(|m| m.unnamed(&place)).filter(|_| !cx.page(|p| p.serves.contains_key(&(place, cx.chain()))))
}

pub(crate) struct AskAll<'q> {
    pub(crate) method: &'q str,
    pub(crate) params: &'q Value,
    pub(crate) how: &'q How,
    pub(crate) floor: Option<u64>,
    pub(crate) all: bool,
}

pub(crate) async fn ask_all(cx: &Ctx, urls: &[String], q: AskAll<'_>) -> (Vec<Came1>, Vec<Why>) {
    let AskAll { method, params, how, floor, all } = q;
    let mut seen: Vec<String> = Vec::new();
    let mut slots: Vec<(String, Option<Missing>)> = Vec::new();
    let mut silent: Vec<String> = Vec::new();
    let mut nodes: Vec<Node<'_>> = Vec::new();
    let mut unread: Vec<Why> = Vec::new();
    for (url, place) in urls.iter().zip(endpoints::places_of(urls.iter().map(String::as_str))) {
        if seen.contains(&place) {
            continue;
        }
        seen.push(place);
        if let Some(m) = cx.passed_over(url) {
            slots.push((url.clone(), Some(m)));
            continue;
        }
        if let Some(t) = silent_now(cx, url) {
            silent.push(url.clone());
            slots.push((url.clone(), Some(Missing::Trouble(t))));
            continue;
        }
        match Node::open(cx, url, how) {
            Some(n) => {
                slots.push((url.clone(), None));
                nodes.push(n.one_ask());
            }
            None => unread.push(address_said(url)),
        }
    }
    let waits_for_every = how.every && matches!(judge::rule_of(&how.tables, method, params), Rule::Most(_));
    let enough = |arrived: &[Came1]| !all && !waits_for_every && judge::enough(&how.tables, method, params, arrived, floor);
    let mut got: Vec<(String, Option<Result<W, Raw>>)> = Vec::new();
    for (n, a) in nodes.iter().zip(side_by_side(cx, &nodes, method, params, &[], &enough, waits_for_every).await) {
        got.push((n.at.clone(), a));
    }
    let again: Vec<usize> = if enough(&arrived(&got)) {
        Vec::new()
    } else {
        (0..got.len()).filter(|i| matches!(&got[*i].1, Some(Err(t)) if asked_again(method, t))).filter(|i| method != CHAIN_ID || cx.memory(|m| m.unnamed(&nodes[*i].place)).is_none()).collect()
    };
    if !again.is_empty() {
        cx.port.sleep(AGAIN_AFTER).await;
        let redo: Vec<Node<'_>> = again.iter().map(|i| nodes[*i].clone()).collect();
        let before: Vec<(String, Option<Result<W, Raw>>)> = got.iter().enumerate().filter(|(i, _)| !again.contains(i)).map(|(_, g)| g.clone()).collect();
        for (i, a) in again.iter().zip(side_by_side(cx, &redo, method, params, &arrived(&before), &enough, waits_for_every).await) {
            got[*i].1 = a;
        }
    }
    let enough_without = !silent.is_empty() && enough(&arrived(&got));
    let mut answers: Vec<Came1> = Vec::new();
    let mut told: Vec<(usize, Told)> = Vec::new();
    for (url, before) in slots {
        let at = cx.row(&url);
        let a = match before {
            Some(m) => Some(Err(m)),
            None => got.iter().find(|(n, _)| *n == url).and_then(|(_, a)| a.clone()).map(|a| match a {
                Ok(w) => {
                    if let Some(m) = judge::unreadable(&how.tables, method, params, &w) {
                        cx.pass_over(&url, &m);
                    }
                    Ok(w)
                }
                Err(t) => {
                    let pass = passes_over(method, &t);
                    let m = Missing::Trouble(t);
                    if pass {
                        cx.pass_over(&url, &m);
                    }
                    Err(m)
                }
            }),
        };
        told.push((at, told_of(a.as_ref().map(|a| a.as_ref()))));
        if let Some(a) = a.filter(|_| !enough_without || !silent.contains(&url)) {
            answers.push((url, a));
        }
    }
    cx.told.borrow_mut().push(Asked { method: method.to_string(), params: params.clone(), nodes: told });
    (answers, unread)
}

fn told_of(a: Option<Result<&W, &Missing>>) -> Told {
    match a {
        Some(Ok(w)) => Told::Answer(w.clone()),
        Some(Err(Missing::Trouble(Raw::Transport(Broke::Short)))) | None => Told::Unwaited,
        Some(Err(m)) => Told::None(m.clone()),
    }
}

fn arrived(got: &[(String, Option<Result<W, Raw>>)]) -> Vec<Came1> {
    got.iter().filter_map(|(n, a)| a.as_ref().map(|a| (n.clone(), a.clone().map_err(Missing::Trouble)))).collect()
}

async fn side_by_side(cx: &Ctx, nodes: &[Node<'_>], method: &str, params: &Value, before: &[Came1], enough: &dyn Fn(&[Came1]) -> bool, waits_for_every: bool) -> Vec<Option<Result<W, Raw>>> {
    let asks: Vec<Local<'_, Result<W, Raw>>> = nodes.iter().map(|n| Box::pin(n.ask(method, params)) as Local<'_, _>).collect();
    until_enough(
        &cx.port,
        asks,
        || Err(Raw::Transport(Broke::Short)),
        |slots| {
            let mut all: Vec<Came1> = before.to_vec();
            all.extend(nodes.iter().zip(slots).filter_map(|(n, a)| a.as_ref().map(|a| (n.at.clone(), a.clone().map_err(Missing::Trouble)))));
            enough(&all)
        },
        |a: &Result<W, Raw>| a.is_ok() && !waits_for_every,
    )
    .await
}

async fn receipts_not_kept(cx: &Ctx, method: &str, how: &How, answers: &mut [Came1], not_yet: &[String]) -> bool {
    if method != "eth_getTransactionReceipt" {
        return false;
    }
    let Some(block) = answers.iter().filter_map(|(_, a)| a.as_ref().ok()?.member("blockNumber").and_then(crate::tx::hex_qty)).max() else { return false };
    let margin = crate::settled::margin_of(cx.chain());
    let mut any = false;
    for (url, a) in answers.iter_mut().filter(|(u, a)| not_yet.contains(u) && matches!(a, Ok(w) if w.is_null())) {
        let Some(n) = Node::open(cx, url, how) else { continue };
        if n.head().await.is_ok_and(|h| h.checked_sub(block).is_some_and(|deep| deep > margin)) {
            *a = Err(Missing::Trouble(Raw::Transport(Broke::ReceiptNotKept { node: n.name(), block })));
            any = true;
        }
    }
    any
}

async fn past_it(cx: &Ctx, url: &str, how: &How, method: &str, params: &Value) -> bool {
    if patience::block_asked(method, params).is_none() {
        return false;
    }
    let Some(n) = Node::open(cx, url, how) else { return false };
    n.head().await.is_ok_and(|h| !patience::short_of(method, params, h))
}

fn behind_of(answers: &[Came1], url: &str) -> bool {
    answers.iter().any(|(u, a)| u == url && matches!(a, Err(Missing::Trouble(t)) if crate::said::block_not_there(t)))
}

pub(crate) async fn ask(cx: &Ctx, urls: &[String], method: &str, params: &Value, how: &How) -> Result<Reading, Trouble> {
    ask_call(cx, urls, method, params, how, false).await.map_err(|(t, _)| t)
}

pub(crate) async fn ask_call(cx: &Ctx, urls: &[String], method: &str, params: &Value, how: &How, call_asked: bool) -> Result<Reading, (Trouble, bool)> {
    if urls.is_empty() {
        return Err((Trouble::text(Code::NoEndpoint, method), false));
    }
    let pauses = judge::NOT_YET_PAUSES;
    let mut round = 0usize;
    let mut last = false;
    loop {
        let (mut answers, unread) = ask_all(cx, urls, AskAll { method, params, how, floor: None, all: false }).await;
        let asked = answers.len() + unread.len();
        let judge_now = |answers: &[Came1]| match how.named {
            Some(facts) => judge::judge_named(facts, answers.to_vec()),
            None => judge::judge_read(&how.tables, method, params, answers.to_vec()),
        };
        let mut judged = judge_now(&answers);
        if let Err(NoReading::NotYet { not_yet, .. }) = &judged {
            let not_yet = not_yet.clone();
            if judge::NOT_YET_METHODS.contains(&method) {
                if receipts_not_kept(cx, method, how, &mut answers, &not_yet).await {
                    judged = judge_now(&answers);
                }
            } else if how.named.is_some() {
                round = pauses.len();
            } else if last || round >= pauses.len() {
                judged = judge::judge_settled(&how.tables, method, params, answers);
            } else {
                let mut all_past = true;
                for u in &not_yet {
                    if behind_of(&answers, u) || !past_it(cx, u, how, method, params).await {
                        all_past = false;
                        break;
                    }
                }
                if all_past {
                    last = true;
                    continue;
                }
            }
        }
        match judged {
            Ok(r) => {
                let unanswered: Vec<Why> = unread.iter().cloned().chain(r.missing.iter().map(|(u, m)| missing_said(u, m))).collect();
                let differed: Vec<Why> = r.differed.iter().map(|u| Why::Differs { node: crate::address::sayable(u) }).collect();
                let sources = r.sources.iter().map(|s| cx.row(s)).collect();
                return Ok(Reading { value: r.value, sources, single_source: r.single_source, unanswered, differed });
            }
            Err(NoReading::NotYet { has, not_yet }) => match pauses.get(round) {
                Some(p) => {
                    round += 1;
                    after_a_beat(cx, *p).await;
                }
                None => return Err((Trouble::new(Code::Disagree, Why::NotYetAt { has: sayable_all(&has), not_yet: sayable_all(&not_yet) }), false)),
            },
            Err(NoReading::Differ(d)) => {
                return Err((Trouble::new(Code::Disagree, Why::Differ { count: d.sources.len(), sources: sayable_all(&d.sources) }), false));
            }
            Err(NoReading::NoneAnswered(missing)) => {
                let first = missing.iter().find_map(|(u, m)| match m {
                    Missing::Trouble(t) => Some((u, t)),
                    _ => None,
                });
                let call = first.is_some_and(|(_, t)| crate::said::refuses_the_call(t));
                let refused: Vec<Why> = unread.iter().cloned().chain(missing.iter().map(|(u, m)| missing_said(u, m))).collect();
                if unread.len() == asked {
                    return Err((no_address_reads(refused), false));
                }
                return Err((none_answered(first.map(|(u, t)| said_trouble(u, t)), missing.iter().any(|(_, m)| shapeless(m, call_asked)), refused), call));
            }
        }
    }
}

pub const MAX_HEAD_LAG: u64 = 64;

pub const HEAD_LAG_MS: u64 = 128_000;

pub fn head_lag(chain: u64) -> u64 {
    MAX_HEAD_LAG.max(crate::deploy::blocks_in(chain, HEAD_LAG_MS))
}

pub const FLOOR_TICK: Duration = Duration::from_secs(1);

pub const FLOOR_TICKS: usize = 30;

struct Heads {
    low: u64,
    n: usize,
    low_at: String,
    high: u64,
    heights: Vec<(String, u64)>,
}

pub(crate) async fn head_block(cx: &Ctx, urls: &[String]) -> Result<(u64, usize), Trouble> {
    let floor = cx.memory(|m| m.floor_among(urls));
    let mut heads = lowest_head(cx, urls, floor).await?;
    let Some(floor) = floor else { return Ok((heads.low, heads.n)) };
    for tick in 0..=FLOOR_TICKS {
        if tick > 0 {
            after_a_beat(cx, FLOOR_TICK).await;
            heads = lowest_head(cx, urls, Some(floor)).await?;
        }
        if let Some(there) = on_floor(&heads.heights, floor) {
            for (url, _) in heads.heights.iter().filter(|(_, h)| *h < floor) {
                cx.pass_over(url, &Missing::Trouble(Raw::Transport(Broke::HeadBehind { node: crate::address::sayable(url), block: floor })));
            }
            return Ok((heads.low, there.len()));
        }
    }
    Err(Trouble::new(Code::Disagree, Why::Behind { node: crate::address::sayable(&heads.low_at), lag: floor - heads.low, high: floor }))
}

pub fn on_floor<T: AsRef<str>>(heights: &[(T, u64)], floor: u64) -> Option<Vec<&(T, u64)>> {
    let (_, head) = judge::reached(heights)?;
    (head >= floor).then(|| heights.iter().filter(|(_, h)| *h >= floor).collect())
}

fn height_of(w: &W) -> Option<u64> {
    wire::to_core(w).and_then(|v| v.as_str().and_then(wei)).and_then(|n| u64::try_from(n).ok())
}

async fn lowest_head(cx: &Ctx, urls: &[String], floor: Option<u64>) -> Result<Heads, Trouble> {
    let chain = cx.chain();
    if urls.is_empty() {
        return Err(Trouble::new(Code::NoEndpoint, Why::NoHeadNode { chain }));
    }
    let how = How::default();
    let (answers, unread) = ask_all(cx, urls, AskAll { method: "eth_blockNumber", params: &none(), how: &how, floor, all: false }).await;
    let asked = answers.len() + unread.len();
    let heights: Vec<(String, u64)> = answers.iter().filter_map(|(u, a)| a.as_ref().ok().and_then(height_of).map(|n| (u.clone(), n))).collect();
    let wide: Vec<Why> = answers
        .iter()
        .filter_map(|(u, a)| match a {
            Ok(w) if height_of(w).is_none() && wire::to_core(w).is_some_and(|v| v.as_str().and_then(wei).is_some()) => {
                cx.pass_over(u, &Missing::Unreadable(wire::write(w)));
                Some(Why::NotHeight { node: crate::address::sayable(u), text: wire::write(w).trim_matches('"').to_string() })
            }
            _ => None,
        })
        .collect();
    let said_height = |u: &str, m: &Missing| match m {
        Missing::Unreadable(text) if text.starts_with('"') => Why::NotHeight { node: crate::address::sayable(u), text: text.trim_matches('"').to_string() },
        other => missing_said(u, other),
    };
    let refusing = |missing: &[(String, Missing)]| {
        let first = missing.iter().find_map(|(u, m)| match m {
            Missing::Trouble(t) => Some(said_trouble(u, t)),
            _ => None,
        });
        let refused: Vec<Why> = unread.iter().cloned().chain(wide.iter().cloned()).chain(missing.iter().map(|(u, m)| said_height(u, m))).collect();
        none_answered(first, !wide.is_empty() || missing.iter().any(|(_, m)| shapeless(m, false)), refused)
    };
    match judge::judge_read(&how.tables, "eth_blockNumber", &none(), answers) {
        Ok(j) => {
            let Some((low_at, low)) = judge::reached(&heights).map(|(i, h)| (heights[i].0.clone(), h)) else { return Err(refusing(&j.missing)) };
            let high = heights.iter().map(|(_, h)| *h).max().unwrap_or(low);
            if high - low > head_lag(chain) {
                return Err(Trouble::new(Code::Disagree, Why::Behind { node: crate::address::sayable(&low_at), lag: high - low, high }));
            }
            Ok(Heads { low, n: heights.len(), low_at, high, heights })
        }
        Err(NoReading::NoneAnswered(missing)) if unread.len() == asked => Err(no_address_reads(unread.iter().cloned().chain(missing.iter().map(|(u, m)| said_height(u, m))).collect())),
        Err(NoReading::NoneAnswered(missing)) => Err(refusing(&missing)),
        Err(_) => Err(Trouble::text(Code::Unreachable, "")),
    }
}

pub(crate) async fn high_head(cx: &Ctx, urls: &[String]) -> Result<u64, Trouble> {
    lowest_head(cx, urls, None).await.map(|h| h.high)
}

enum Timed<T> {
    Read(T),
    Without(Why),
    Shapeless(Why),
}

async fn times<T>(cx: &Ctx, urls: &[String], params: &Value, read: impl Fn(&str, &W) -> Timed<T>) -> Result<Vec<(String, T)>, Trouble> {
    if urls.is_empty() {
        return Err(Trouble::new(Code::NoEndpoint, Why::NoTimeNode { chain: cx.chain() }));
    }
    let how = How::default();
    let (answers, unread) = ask_all(cx, urls, AskAll { method: "eth_getBlockByNumber", params, how: &how, floor: None, all: false }).await;
    let asked = answers.len() + unread.len();
    let mut seen: Vec<(String, T)> = Vec::new();
    let mut refused: Vec<Why> = unread.clone();
    let mut first: Option<Trouble> = None;
    let mut shape = false;
    for (url, got) in answers {
        match got {
            Ok(w) => match read(&url, &w) {
                Timed::Read(t) => seen.push((url, t)),
                Timed::Without(why) => refused.push(why),
                Timed::Shapeless(why) => {
                    shape = true;
                    if matches!(why, Why::NoTime { .. }) {
                        cx.pass_over(&url, &Missing::Unreadable(wire::write(&w)));
                    }
                    refused.push(why);
                }
            },
            Err(Missing::Trouble(t)) => {
                first.get_or_insert_with(|| said_trouble(&url, &t));
                refused.push(node_why(&url, &t));
            }
            Err(Missing::Unreadable(_)) => {
                shape = true;
                refused.push(Why::Unreadable { node: crate::address::sayable(&url) });
            }
        }
    }
    match seen.is_empty() {
        false => Ok(seen),
        true if unread.len() == asked => Err(no_address_reads(refused)),
        true => Err(none_answered(first, shape, refused)),
    }
}

fn quantity_in(w: &W, k: &str) -> Option<u64> {
    w.member(k).and_then(W::as_str).and_then(wei).and_then(|n| u64::try_from(n).ok())
}

pub(crate) async fn head_time(cx: &Ctx, urls: &[String]) -> Result<(u64, u64, usize), Trouble> {
    let params = Value::Arr(vec![Value::Str("latest".into()), Value::Bool(false)]);
    let seen = times(cx, urls, &params, |url, w| {
        let node = crate::address::sayable(url);
        match wire::to_core(w) {
            Some(Value::Obj(_)) => match (quantity_in(w, "timestamp"), quantity_in(w, "number")) {
                (Some(t), Some(n)) => Timed::Read((t, n)),
                _ => Timed::Shapeless(Why::NoTime { node }),
            },
            Some(Value::Null) => Timed::Without(Why::Unreadable { node }),
            _ => Timed::Shapeless(Why::Unreadable { node }),
        }
    })
    .await?;
    let (t, n) = seen.iter().map(|(_, x)| *x).max_by_key(|(t, n)| (*n, *t)).unwrap_or_default();
    Ok((t, n, seen.len()))
}

pub(crate) async fn block_time(cx: &Ctx, urls: &[String], number: u64) -> Result<u64, Trouble> {
    let params = Value::Arr(crate::scan::block_params(number));
    let seen = times(cx, urls, &params, |url, w| {
        if w.is_null() {
            return Timed::Without(Why::NoTime { node: crate::address::sayable(url) });
        }
        quantity_in(w, "timestamp").map_or_else(|| Timed::Shapeless(Why::NoTime { node: crate::address::sayable(url) }), Timed::Read)
    })
    .await?;
    let alike: Vec<(&str, Vec<u8>)> = seen.iter().map(|(u, t)| (u.as_str(), t.to_be_bytes().to_vec())).collect();
    if let Some(i) = judge::alike_among(&alike) {
        return Ok(seen[i].1);
    }
    if seen.iter().all(|(_, x)| *x == seen[0].1) {
        return Ok(seen[0].1);
    }
    let sources: Vec<String> = seen.iter().map(|(u, _)| u.clone()).collect();
    Err(Trouble::new(Code::Disagree, Why::Differ { count: sources.len(), sources: sayable_all(&sources) }))
}

enum Named {
    Chain(u64),
    None,
    Unheard,
}

fn chain_named(said: &Result<W, Raw>) -> Named {
    match said {
        Ok(w) => crate::scan::chain_served(w).map_or(Named::None, Named::Chain),
        Err(t) if lacks_the_method(CHAIN_ID, t) => Named::None,
        Err(_) => Named::Unheard,
    }
}

async fn hear_chains(cx: &Ctx, all: bool) -> Vec<String> {
    let chain = cx.chain();
    let unknown: Vec<String> = cx.table.nodes.iter().filter(|u| {
        let place = place_of(u);
        !cx.page(|p| p.serves.contains_key(&(place.clone(), chain))) && cx.memory(|m| m.unnamed(&place)).is_none()
    }).cloned().collect();
    if unknown.is_empty() {
        return Vec::new();
    }
    let (answers, _) = ask_all(cx, &unknown, AskAll { method: CHAIN_ID, params: &none(), how: &How::default(), floor: None, all }).await;
    let mut names_none = Vec::new();
    for (url, got) in answers {
        let said = got.or_else(|m| match m {
            Missing::Unreadable(_) => Ok(W::of(wire::Body::Null)),
            Missing::Trouble(t) => Err(t),
        });
        match chain_named(&said) {
            Named::Chain(id) => {
                cx.page(|p| p.serves.insert((place_of(&url), chain), id));
            }
            Named::None => names_none.push(place_of(&url)),
            Named::Unheard => {}
        }
    }
    names_none
}

pub(crate) async fn serving(cx: &Ctx) -> Result<(Vec<String>, Vec<Why>), Trouble> {
    let chain = cx.chain();
    let names_none = hear_chains(cx, false).await;
    let mut kept = Vec::new();
    let mut left: Vec<Why> = Vec::new();
    for url in &cx.table.nodes {
        let place = place_of(url);
        let served = cx.page(|p| p.serves.get(&(place.clone(), chain)).copied());
        if let Some(serves) = crate::scan::serves_another(served, chain) {
            left.push(Why::WrongChainNode { node: crate::address::sayable(url), serves, chain });
            continue;
        }
        if served.is_none() && !names_none.contains(&place) {
            cx.page(|p| p.unheard.entry(url.clone()).or_default().insert(chain));
        }
        kept.push(url.clone());
    }
    if kept.is_empty() && !left.is_empty() {
        return Err(Trouble::new(Code::WrongChain, Why::Each(left)));
    }
    Ok((kept, left))
}

pub(crate) async fn open_each(cx: &Ctx) -> Result<(Vec<String>, Vec<Why>), Trouble> {
    if cx.table.nodes.is_empty() {
        return Err(Trouble::text(Code::NoEndpoint, cx.chain().to_string()));
    }
    hear_chains(cx, true).await;
    let (kept, mut left) = serving(cx).await?;
    let mut seen: Vec<String> = Vec::new();
    let mut nodes: Vec<String> = Vec::new();
    for url in kept {
        let place = place_of(&url);
        if seen.contains(&place) {
            continue;
        }
        seen.push(place);
        match crate::address::parse(&url) {
            Some(_) => nodes.push(url),
            None => left.push(address_said(&url)),
        }
    }
    if nodes.is_empty() {
        return Err(no_address_reads(left));
    }
    Ok((nodes, left))
}

#[derive(Clone, Debug, PartialEq)]
pub enum AsHeld {
    Held(Value),
    Nobody,
    Unread,
    NoNode,
}

async fn holding(cx: &Ctx, urls: &[String], tx: &str, held: fn(&W) -> bool) -> Vec<(String, Option<Result<W, Raw>>)> {
    let params = Value::Arr(vec![Value::Str(tx.to_string())]);
    let nodes: Vec<Option<Node<'_>>> = urls.iter().map(|u| Node::open(cx, u, &How::default())).collect();
    let asks: Vec<Local<'_, Option<Result<W, Raw>>>> = nodes.iter().map(|n| {
        let params = &params;
        Box::pin(async move {
            match n {
                Some(n) => Some(n.call("eth_getTransactionByHash", params, Some(ONE_ASK)).await),
                None => None,
            }
        }) as Local<'_, _>
    }).collect();
    let came = until_enough(&cx.port, asks, || None, |slots| slots.iter().any(|g| matches!(g, Some(Some(Ok(w))) if held(w))), |g| matches!(g, Some(Ok(_)))).await;
    let came: Vec<(String, Option<Result<W, Raw>>)> = urls.iter().cloned().zip(came.into_iter().map(Option::flatten)).collect();
    let told = came.iter().map(|(u, a)| (cx.row(u), told_of(a.as_ref().map(|a| a.as_ref().map_err(|t| Missing::Trouble(t.clone()))).as_ref().map(|a| a.as_ref().map(|w| *w))))).collect();
    cx.told.borrow_mut().push(Asked { method: "eth_getTransactionByHash".to_string(), params: params.clone(), nodes: told });
    came
}

pub(crate) async fn tx_known(cx: &Ctx, urls: &[String], hash: &[u8; 32]) -> bool {
    holding(cx, urls, &zikaron::hexfmt::encode(hash), |w| !w.is_null()).await.iter().any(|(_, g)| matches!(g, Some(Ok(w)) if !w.is_null()))
}

pub(crate) async fn tx_as_held(cx: &Ctx, urls: &[String], hash: &[u8; 32]) -> AsHeld {
    if urls.is_empty() {
        return AsHeld::NoNode;
    }
    let mut without: Vec<&str> = Vec::new();
    let came = holding(cx, urls, &zikaron::hexfmt::encode(hash), |w| !w.is_null() && matches!(wire::to_core(w), Some(Value::Obj(_)))).await;
    for (at, g) in &came {
        match g {
            Some(Ok(w)) if w.is_null() => without.push(at),
            Some(Ok(w)) => {
                if let Some(v @ Value::Obj(_)) = wire::to_core(w) {
                    return AsHeld::Held(v);
                }
            }
            _ => {}
        }
    }
    if distinct_places(without) >= distinct_places(urls.iter().map(String::as_str)).min(2) {
        AsHeld::Nobody
    } else {
        AsHeld::Unread
    }
}

pub(crate) async fn balance(cx: &Ctx, urls: &[String], who: &[u8; 20]) -> Result<(u128, Reading), Trouble> {
    let (height, _) = head_block(cx, urls).await?;
    let params = Value::Arr(vec![Value::Str(zikaron::hexfmt::encode(who)), Value::Str(format!("0x{height:x}"))]);
    let r = ask(cx, urls, "eth_getBalance", &params, &How::default()).await?;
    let hex = match &r.value {
        Value::Str(s) => s.clone(),
        other => return Err(Trouble::new(Code::ChainShape, Why::BalanceNotText(format!("{other:?}")))),
    };
    let n = wei(&hex).ok_or_else(|| Trouble::new(Code::ChainShape, Why::BalanceNotQty(hex.clone())))?;
    Ok((n, r))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeeReading {
    pub base: Option<u64>,
    pub fees: Fees,
}

pub(crate) async fn fee_reading(cx: &Ctx, urls: &[String]) -> FeeReading {
    use crate::send::{base_fee_of, tip_of, tip_params};
    let Ok((height, _)) = head_block(cx, urls).await else { return FeeReading { base: None, fees: Fees::fallback() } };
    let how = How::default();
    let block = Value::Arr(crate::scan::block_params(height));
    let base = ask(cx, urls, "eth_getBlockByNumber", &block, &how).await.ok().and_then(|r| base_fee_of(&r.value));
    let tip = ask(cx, urls, "eth_feeHistory", &tip_params(height), &how).await.ok().and_then(|r| tip_of(&r.value));
    FeeReading { base, fees: Fees::of(base, tip) }
}
