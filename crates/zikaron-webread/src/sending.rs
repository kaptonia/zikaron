use crate::endpoints::places_of;
use crate::machine::{grace_after, ms, until_enough, Local, Port};
use crate::node::{self, ask, ask_call, code_of, said_trouble, tx_known, How, Node};
use crate::nonce::{first_free, holds, of_this, Gap, Own, Place, COUNT};
use crate::page::Ctx;
use crate::rpc::{Broke, Trouble as Raw, BROADCAST};
use crate::said::{Refusal, RATE_BACKOFF};
use crate::send::{said_of, still_open, taken, two_alike, with_carried, Confirm, Heard, Said, Taken, DATA_FEE_ORACLE, GAS_MAX, ONE_ASK};
use crate::trouble::{Code, Trouble, Why};
use crate::wire::W;
use std::future::poll_fn;
use std::task::{Context, Poll};
use std::time::Duration;
use zikaron::hexfmt;
use zikaron::json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    pub node: usize,
    pub latest: Option<u64>,
    pub pending: Option<u64>,
}

enum Counted {
    Latest(Option<u64>, Vec<Option<bool>>),
    Pending(Option<u64>),
}

async fn counts_read(cx: &Ctx, urls: &[String], from: &[u8; 20], own: &[Own], enough: impl Fn(&[Place]) -> bool) -> Vec<Place> {
    let mut seen: Vec<String> = Vec::new();
    let mut lanes: Vec<(usize, bool, Node<'_>)> = Vec::new();
    for (url, key) in urls.iter().zip(places_of(urls.iter().map(String::as_str))) {
        if seen.contains(&key) {
            continue;
        }
        if cx.passed_over(url).is_none() && crate::address::parse(url).is_some() {
            for pending in [true, false] {
                lanes.push((seen.len(), pending, Node::at(cx, url).one_ask()));
            }
        }
        seen.push(key);
    }
    let gathered = |slots: &[Option<Counted>]| -> Vec<Place> {
        let mut out = vec![Place::default(); seen.len()];
        for ((i, _, _), s) in lanes.iter().zip(slots) {
            match s {
                Some(Counted::Latest(l, held)) => (out[*i].latest, out[*i].held) = (*l, held.clone()),
                Some(Counted::Pending(p)) => out[*i].pending = *p,
                None => {}
            }
        }
        out
    };
    let asks: Vec<Local<'_, Counted>> = lanes.iter().map(|(_, pending, n)| Box::pin(counted(n, *pending, from, own)) as Local<'_, _>).collect();
    let got = until_enough(&cx.port, asks, || Counted::Pending(None), |slots| enough(&gathered(slots)), |s| matches!(s, Counted::Latest(Some(_), _) | Counted::Pending(Some(_)))).await;
    gathered(&got)
}

async fn counted(n: &Node<'_>, pending: bool, from: &[u8; 20], own: &[Own]) -> Counted {
    if pending {
        return Counted::Pending(n.ask(COUNT, &crate::send::nonce_params(from)).await.ok().and_then(|w| crate::tx::hex_qty(&w)));
    }
    let latest = Value::Arr(vec![Value::Str(hexfmt::encode(from)), Value::Str("latest".into())]);
    let Some(l) = n.ask(COUNT, &latest).await.ok().and_then(|w| crate::tx::hex_qty(&w)) else { return Counted::Latest(None, Vec::new()) };
    let mut held = Vec::new();
    for o in own {
        held.push(match o.nonce >= l {
            true => n.call("eth_getTransactionByHash", &Value::Arr(vec![Value::Str(hexfmt::encode(&o.tx))]), None).await.ok().map(|w| holds(&w, from, o.nonce)),
            false => Some(false),
        });
    }
    Counted::Latest(Some(l), held)
}

pub(crate) async fn next(cx: &Ctx, urls: &[String], from: &[u8; 20], own: &[Own]) -> Result<(u64, Vec<Count>), Trouble> {
    let own = of_this(own, cx.chain(), from);
    let settled = |places: &[Place]| {
        let whole: Vec<&Place> = places.iter().filter(|p| p.whole()).collect();
        if whole.len() == places.len() {
            return true;
        }
        if whole.len() < 2 {
            return false;
        }
        first_free(&whole, places.len(), &own).is_some_and(|at| !whole.iter().any(|p| p.count().is_some_and(|c| c > at)) && !own.iter().any(|o| o.nonce == at))
    };
    let places = counts_read(cx, urls, from, &own, settled).await;
    let mut seen: Vec<String> = Vec::new();
    let rows: Vec<&String> = urls.iter().filter(|u| {
        let place = crate::endpoints::place_of(u);
        let fresh = !seen.contains(&place);
        seen.push(place);
        fresh
    }).collect();
    let counts = rows.iter().zip(&places).map(|(u, p)| Count { node: cx.row(u), latest: p.latest, pending: p.pending }).collect();
    if let Some(n) = first_free(&places.iter().collect::<Vec<_>>(), places.len(), &own) {
        return Ok((n, counts));
    }
    let r = ask(cx, urls, COUNT, &crate::send::nonce_params(from), &How::default()).await?;
    let node = urls.first().map(|u| crate::address::sayable(u)).unwrap_or_default();
    r.value.as_str().and_then(node::wei).and_then(|n| u64::try_from(n).ok()).map(|n| (n, counts)).ok_or_else(|| Trouble::new(Code::Unreachable, Why::NonceUnread { node }))
}

pub(crate) async fn gap(cx: &Ctx, urls: &[String], from: &[u8; 20], own: &[Own], nonce: u64) -> Option<Gap> {
    let own: Vec<Own> = of_this(own, cx.chain(), from).into_iter().filter(|o| o.nonce < nonce).collect();
    let reached = |places: &[Place]| places.iter().any(|p| p.latest.is_some_and(|l| l >= nonce));
    let places = counts_read(cx, urls, from, &own, reached).await;
    if reached(&places) || !places.iter().all(|p| p.whole() && p.held.iter().all(Option::is_some)) {
        return None;
    }
    first_free(&places.iter().collect::<Vec<_>>(), places.len(), &own).filter(|at| *at < nonce).map(|next| Gap { next, nonce })
}

pub(crate) async fn gas(cx: &Ctx, urls: &[String], call: &Value, every: bool) -> Result<u64, Trouble> {
    let (height, _) = node::head_block(cx, urls).await?;
    let params = Value::Arr(vec![call.clone(), Value::Str(format!("0x{height:x}"))]);
    let how = How { every, ..How::default() };
    let r = ask_call(cx, urls, "eth_estimateGas", &params, &how, true).await.map_err(|(t, about)| if about { Trouble::new(Code::GasRefused, t.why) } else { t })?;
    let Value::Str(hex) = &r.value else { return Err(Trouble::new(Code::ChainShape, Why::GasNotText(format!("{:?}", r.value)))) };
    let n = crate::send::quantity_128(hex).ok_or_else(|| Trouble::new(Code::ChainShape, Why::GasNotQty(hex.clone())))?;
    if n > u128::from(GAS_MAX) {
        return Err(Trouble::text(Code::GasRefused, format!("{n} > {GAS_MAX}")));
    }
    Ok(n as u64)
}

pub(crate) async fn data_fee(cx: &Ctx, urls: &[String], payload: &[u8]) -> Result<u128, Trouble> {
    let how = How::default();
    let unread = |method: &str| Trouble::text(Code::ChainShape, Broke::Unread { method: method.to_string() }.evidence());
    let at = hexfmt::encode(&DATA_FEE_ORACLE);
    let code = ask(cx, urls, "eth_getCode", &Value::Arr(vec![Value::Str(at.clone()), Value::Str("latest".into())]), &how).await?.value;
    let code = code.as_str().and_then(hexfmt::decode).ok_or_else(|| unread("eth_getCode"))?;
    if code.is_empty() {
        return Ok(0);
    }
    let call = Value::Obj(vec![("data".into(), Value::Str(hexfmt::encode(&crate::send::data_fee_call(payload)))), ("to".into(), Value::Str(at))]);
    let fee = ask(cx, urls, "eth_call", &Value::Arr(vec![call, Value::Str("latest".into())]), &how).await?.value;
    crate::send::data_fee_of(&fee).ok_or_else(|| unread("eth_call"))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sent {
    pub tx: [u8; 32],
    pub took: Vec<usize>,
    pub refused: Vec<(usize, Trouble)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unsent {
    pub trouble: Trouble,
    pub refused: Vec<(usize, Trouble)>,
    pub outright: bool,
}

async fn submit(n: &Node<'_>, raw: &[u8], hash: &[u8; 32]) -> Result<(), Raw> {
    let sent = n.call(BROADCAST, &Value::Arr(vec![Value::Str(hexfmt::encode(raw))]), None).await?;
    let echoed = sent.as_str().and_then(hexfmt::decode).unwrap_or_default();
    if echoed != hash {
        return Err(Raw::Transport(Broke::EchoNotOurs));
    }
    Ok(())
}

pub(crate) async fn one_takes(cx: &Ctx, urls: &[String], raw: &[u8]) -> Result<Sent, Unsent> {
    let hash = zikaron::cryptox::keccak256(raw);
    let mut refused: Vec<(usize, Trouble)> = Vec::new();
    for url in urls.iter().filter(|u| crate::address::parse(u).is_some()) {
        let e = match submit(&Node::at(cx, url), raw, &hash).await {
            Ok(()) => return Ok(Sent { tx: hash, took: vec![cx.row(url)], refused }),
            Err(e) => e,
        };
        let t = said_trouble(url, &e);
        if matches!(t.code, Code::AlreadyPending | Code::NonceUsed) && tx_known(cx, urls, &hash).await {
            return Ok(Sent { tx: hash, took: Vec::new(), refused });
        }
        refused.push((cx.row(url), t.clone()));
        if t.code != Code::RateLimited && !t.network() {
            return Err(Unsent { trouble: t, refused, outright: crate::said::refused_outright(&e) });
        }
    }
    if tx_known(cx, urls, &hash).await {
        return Ok(Sent { tx: hash, took: Vec::new(), refused });
    }
    let trouble = refused.last().map_or_else(|| Trouble::new(Code::Unreachable, Why::NoNodes), |(_, t)| t.clone());
    Err(Unsent { trouble, refused, outright: false })
}

pub const EVERY_NODE_LIMITED: [Duration; 3] = [Duration::from_secs(3), Duration::from_secs(8), Duration::from_secs(15)];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Away {
    Outright,
    Used,
    Limited,
    Unknown,
}

enum Handed {
    Took,
    Echoed(Raw),
    Not(Raw, Away),
}

async fn hand(cx: &Ctx, url: &str, raw: &[u8], hash: &[u8; 32]) -> Handed {
    let n = Node::at(cx, url);
    let mut pauses = RATE_BACKOFF.iter();
    loop {
        let t = match submit(&n, raw, hash).await {
            Ok(()) => return Handed::Took,
            Err(t) => t,
        };
        if crate::said::says_rate_limited(&t) {
            if let Some(p) = pauses.next() {
                cx.port.sleep(*p).await;
                continue;
            }
        }
        if t == Raw::Transport(Broke::EchoNotOurs) {
            return Handed::Echoed(t);
        }
        let r = crate::said::refusal(&t);
        let asks = matches!(t, Raw::Transport(_)) || matches!(r, Some(Refusal::Pending | Refusal::NonceUsed));
        if asks && tx_known(cx, &[url.to_string()], hash).await {
            return Handed::Took;
        }
        let limited = crate::said::says_rate_limited(&t) || matches!(&r, Some(Refusal::Coded(said) | Refusal::Other(said)) if said.to_lowercase().contains("too many request"));
        let away = match r {
            Some(Refusal::NonceUsed) => Away::Used,
            _ if limited => Away::Limited,
            _ if crate::said::refused_outright(&t) => Away::Outright,
            _ => Away::Unknown,
        };
        return Handed::Not(t, away);
    }
}

pub(crate) async fn every_takes(cx: &Ctx, urls: &[String], raw: &[u8]) -> Result<Sent, Unsent> {
    let hash = zikaron::cryptox::keccak256(raw);
    let mut left: Vec<String> = urls.iter().filter(|u| crate::address::parse(u).is_some()).cloned().collect();
    let mut took: Vec<usize> = Vec::new();
    let mut each: Vec<(String, Raw, Away)> = Vec::new();
    let mut echoed: Option<(String, Raw)> = None;
    let mut pauses = EVERY_NODE_LIMITED.iter();
    loop {
        for url in &left {
            match hand(cx, url, raw, &hash).await {
                Handed::Took => took.push(cx.row(url)),
                Handed::Echoed(t) => {
                    echoed = Some((url.clone(), t));
                    break;
                }
                Handed::Not(t, away) => each.push((url.clone(), t, away)),
            }
        }
        let wrong = |t: &Raw| matches!(code_of(t), Code::InsufficientFunds | Code::Underpriced | Code::GasTooLow | Code::ContractRefused);
        let worth = each.iter().any(|(_, _, a)| *a == Away::Limited) && !each.iter().any(|(_, t, a)| *a == Away::Used || wrong(t));
        if !took.is_empty() || echoed.is_some() || !worth {
            break;
        }
        let Some(pause) = pauses.next() else { break };
        cx.port.sleep(*pause).await;
        left = each.iter().filter(|(_, _, a)| *a == Away::Limited).map(|(u, _, _)| u.clone()).collect();
        each.retain(|(_, _, a)| *a != Away::Limited);
    }
    let outright = none_took(&each);
    let mut refused: Vec<(usize, Trouble)> = each.iter().map(|(u, t, _)| (cx.row(u), said_trouble(u, t))).collect();
    if let Some((url, t)) = &echoed {
        refused.push((cx.row(url), said_trouble(url, t)));
    }
    if !took.is_empty() {
        return Ok(Sent { tx: hash, took, refused });
    }
    let trouble = refused.last().map_or_else(|| Trouble::new(Code::Unreachable, Why::NoNodes), |(_, t)| t.clone());
    Err(Unsent { trouble, refused, outright: outright && echoed.is_none() })
}

fn none_took(each: &[(String, Raw, Away)]) -> bool {
    let any = |which: Away| each.iter().any(|(_, _, a)| *a == which);
    let used = crate::endpoints::distinct_places(each.iter().filter(|(_, _, a)| *a == Away::Used).map(|(u, _, _)| u.as_str())) >= 2;
    let one_alone_says_used = any(Away::Used) && !used && !any(Away::Outright) && any(Away::Limited);
    !each.is_empty() && !one_alone_says_used && !any(Away::Unknown)
}

struct Lanes<'a, R> {
    out: Vec<Option<Local<'a, R>>>,
    mail: Vec<Option<R>>,
}

impl<'a, R: Clone> Lanes<'a, R> {
    fn new(n: usize) -> Lanes<'a, R> {
        Lanes { out: (0..n).map(|_| None).collect(), mail: vec![None; n] }
    }

    fn poll(&mut self, cx: &mut Context<'_>) {
        for (out, mail) in self.out.iter_mut().zip(&mut self.mail) {
            if let Some(Poll::Ready(r)) = out.as_mut().map(|f| f.as_mut().poll(cx)) {
                *out = None;
                *mail = Some(r);
            }
        }
    }

    fn busy(&self) -> bool {
        self.out.iter().any(Option::is_some)
    }

    fn carried(&mut self) -> Vec<(usize, R)> {
        self.mail.iter_mut().enumerate().filter_map(|(i, m)| m.take().map(|r| (i, r))).collect()
    }
}

type Receipt = Option<Result<W, Raw>>;

async fn at_once<'a, R: Clone>(port: &Port, mine: &mut Lanes<'a, R>, mut beside: impl FnMut(&mut Context<'_>), ask: impl Fn(usize) -> Local<'a, R>, enough: impl Fn(&[(usize, R)], &[usize]) -> bool, answered: impl Fn(&R) -> bool) -> Vec<(usize, R)> {
    let began = port.now();
    let at: Vec<usize> = (0..mine.out.len()).filter(|i| mine.out[*i].is_none()).collect();
    for i in &at {
        mine.out[*i] = Some(ask(*i));
    }
    let mut came: Vec<(usize, R)> = Vec::new();
    let mut until: Option<u64> = None;
    poll_fn(|cx| {
        beside(cx);
        for i in 0..mine.out.len() {
            let Some(asking) = mine.out[i].as_mut() else { continue };
            let Poll::Ready(r) = asking.as_mut().poll(cx) else { continue };
            mine.out[i] = None;
            if !at.contains(&i) {
                mine.mail[i] = Some(r);
                continue;
            }
            let first = answered(&r);
            came.push((i, r));
            came.sort_by_key(|(i, _)| *i);
            let pending: Vec<usize> = at.iter().copied().filter(|i| mine.out[*i].is_some()).collect();
            if at.len() == 1 || enough(&came, &pending) {
                return Poll::Ready(());
            }
            if until.is_none() && first {
                until = Some(port.now().saturating_add(grace_after(port.now() - began)));
            }
        }
        if at.iter().all(|i| mine.out[*i].is_none()) {
            return Poll::Ready(());
        }
        until.map_or(Poll::Pending, |until| port.reached(until))
    })
    .await;
    came
}

struct Watch<'a> {
    port: &'a Port,
    nodes: &'a [Node<'a>],
    receipts: Lanes<'a, Receipt>,
    heads: Lanes<'a, Option<u64>>,
}

impl<'a> Watch<'a> {
    async fn wait(&mut self, until: u64, for_receipts: bool) {
        poll_fn(|cx| {
            self.receipts.poll(cx);
            self.heads.poll(cx);
            if for_receipts && !self.receipts.busy() { Poll::Ready(()) } else { self.port.reached(until) }
        })
        .await
    }

    async fn pause(&mut self, d: Duration) {
        self.wait(self.port.now().saturating_add(ms(d)), false).await
    }

    async fn ask_receipts(&mut self, q: &'a Value, within: Option<Duration>, enough: impl Fn(&[(usize, Receipt)], &[usize]) -> bool) -> Vec<(usize, Receipt)> {
        let nodes = self.nodes;
        let heads = &mut self.heads;
        at_once(self.port, &mut self.receipts, |cx| heads.poll(cx), |i| Box::pin(async move { Some(nodes[i].call("eth_getTransactionReceipt", q, within).await) }), enough, |r| matches!(r, Some(Ok(_)))).await
    }

    async fn ask_heads(&mut self, empty: &'a Value, within: Duration, base: Option<u64>) -> Vec<u64> {
        let nodes = self.nodes;
        self.heads.carried();
        let receipts = &mut self.receipts;
        let past = |h: &Option<u64>| matches!((h, base), (Some(h), Some(b)) if *h > b);
        let ask = |i: usize| -> Local<'a, Option<u64>> { Box::pin(async move { nodes[i].call("eth_blockNumber", empty, Some(within)).await.ok().as_ref().and_then(crate::action::height) }) };
        at_once(self.port, &mut self.heads, |cx| receipts.poll(cx), ask, |came, _| came.iter().any(|(_, h)| past(h)), Option::is_some).await.into_iter().filter_map(|(_, h)| h).collect()
    }
}

pub(crate) async fn confirm(cx: &Ctx, urls: &[String], hash: &[u8; 32], wait: Duration, backoff: &[Duration]) -> (Confirm, Vec<(usize, Said)>) {
    let nodes: Vec<Node<'_>> = urls.iter().filter(|u| crate::address::parse(u).is_some()).map(|u| Node::at(cx, u)).collect();
    if nodes.is_empty() {
        return (Confirm::Unreachable(Broke::NoEndpoint.evidence()), Vec::new());
    }
    let deadline = cx.port.now().saturating_add(ms(wait));
    let left = || Duration::from_millis(deadline.saturating_sub(cx.port.now()));
    let (q, empty) = (Value::Arr(vec![Value::Str(hexfmt::encode(hash))]), node::none());
    let places: Vec<String> = nodes.iter().map(|n| n.place.clone()).collect();
    let names: Vec<String> = nodes.iter().map(Node::name).collect();
    let mut watch = Watch { port: &cx.port, nodes: &nodes, receipts: Lanes::new(nodes.len()), heads: Lanes::new(nodes.len()) };
    let mut heard = Heard { latest: vec![None; nodes.len()], ever_answered: false, last: None };
    let each = |h: &Heard| nodes.iter().zip(&h.latest).map(|(n, s)| (cx.row(&n.at), s.clone().unwrap_or(Said::Lost))).collect::<Vec<_>>();
    let mut split_pauses = crate::judge::NOT_YET_PAUSES.iter();
    let (mut round, mut seen, mut base, mut watched, mut ask_receipt) = (0usize, false, None, false, true);
    let said = |came: &[(usize, Receipt)], before: &[(usize, Said)]| with_carried(came.iter().map(|(i, r)| (*i, said_of(r))).collect(), before);
    loop {
        let mut has: Vec<(String, (u64, u64))> = Vec::new();
        let mut has_names: Vec<String> = Vec::new();
        let mut not_yet: Vec<String> = Vec::new();
        let (mut odd, mut cut) = (false, false);
        if ask_receipt {
            let before = said(&watch.receipts.carried(), &[]);
            cut = !wait.is_zero() && left().is_zero();
            let within = (!wait.is_zero()).then(|| left().min(ONE_ASK));
            let came = if cut {
                Vec::new()
            } else {
                watch
                    .ask_receipts(&q, within, |came, pending| {
                        let said = said(came, &before);
                        two_alike(&said, &places) || (!wait.is_zero() && said.iter().any(|(_, s)| matches!(s, Said::NotYet)) && !still_open(&said, pending, &places))
                    })
                    .await
            };
            for (i, s) in &said(&came, &before) {
                heard.take(*i, s);
                match s {
                    Said::Has(receipt) => {
                        if !seen {
                            round = 0;
                        }
                        seen = true;
                        has.push((places[*i].clone(), *receipt));
                        has_names.push(names[*i].clone());
                    }
                    Said::Odd => odd = true,
                    Said::NotYet => not_yet.push(names[*i].clone()),
                    Said::Failed(_) | Said::Lost => {}
                }
            }
        }
        let all_not_yet = ask_receipt && has.is_empty() && !odd && !not_yet.is_empty();
        if !has.is_empty() && !cut {
            match taken(&has, not_yet.len()) {
                Taken::Counts((status, block_number)) => return (Confirm::Included { status, block_number }, each(&heard)),
                Taken::Split if wait.is_zero() => match split_pauses.next() {
                    Some(pause) => {
                        watch.pause(*pause).await;
                        continue;
                    }
                    None => return (Confirm::Split { has: has_names, not_yet }, each(&heard)),
                },
                Taken::Split | Taken::Differ => {}
            }
        }
        if left().is_zero() {
            watch.wait(deadline.saturating_add(ms(ONE_ASK)), true).await;
            for (i, r) in watch.receipts.carried() {
                heard.take(i, &said_of(&r));
            }
            let each = each(&heard);
            return (heard.verdict(&places, &names), each);
        }
        let pause = backoff.get(round.min(backoff.len().saturating_sub(1))).map_or(Duration::ZERO, |p| (*p).min(left()));
        round += 1;
        if !watched && !wait.is_zero() && !seen && all_not_yet && !cut {
            watched = true;
            base = cx.memory(|m| m.head_at_broadcast(hash));
            ask_receipt = base.is_none();
        }
        watch.pause(pause).await;
        if ask_receipt {
            continue;
        }
        cx.memory(|m| m.new_head());
        let heads = if left().is_zero() { Vec::new() } else { watch.ask_heads(&empty, left().min(ONE_ASK), base).await };
        if !matches!((heads.iter().max(), base), (Some(h), Some(b)) if *h <= b) {
            base = None;
            ask_receipt = true;
            round = 0;
        }
    }
}
