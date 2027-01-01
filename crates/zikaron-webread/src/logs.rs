use crate::action::cut_again;
use crate::endpoints::distinct_places;
use crate::machine::{until_enough, Local};
use crate::node::{after_a_beat, none, Node};
use crate::page::{Ctx, Indexed};
use crate::patience::{self, Class, CHAIN_ID};
use crate::rpc::{Trouble, GET_LOGS};
use crate::scan::{
    block_params, endpoint_serves, filter_key, index_tail_pauses, logs_bytes, logs_question, logs_to, merged, span_of, subject_groups, AgreedLogs, Asked, Cut, FromIndex, IndexMiss, IndexSaid, LogFilter, Refusal, Unindexed,
};
use crate::settled::{self, block_of, Entry, Key, Settling};
use crate::wire::W;
use std::rc::Rc;
use std::time::Duration;

struct Lane<'a> {
    cx: &'a Ctx,
    node: Node<'a>,
    list: &'a str,
}

type Read = (Vec<W>, Vec<Settling>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogsSaid {
    Read(usize),
    Refused(Refusal),
    Unwaited,
}

pub(crate) async fn logs_agreed(cx: &Ctx, urls: &[String], filter: &LogFilter, from: u64, to: u64) -> (AgreedLogs, Vec<(usize, LogsSaid)>) {
    let nodes: Vec<Node<'_>> = urls.iter().map(|u| Node::at(cx, u)).collect();
    let places: Vec<String> = nodes.iter().map(|n| n.place.clone()).collect();
    let list = settled::nodes_of(places.iter().map(String::as_str));
    let mut got = lanes(cx, &nodes, &list, filter, from, to).await;
    let again = cut_again(&got, |g| matches!(g, Some(Ok(_))), |g| matches!(g, Some(Err(r)) if r.cut()));
    if !again.is_empty() {
        let spots: Vec<String> = again.iter().map(|i| places[*i].clone()).collect();
        let _cut = cx.cut_at(&spots);
        let redo: Vec<Node<'_>> = again.iter().map(|i| nodes[*i].clone()).collect();
        for (i, g) in again.into_iter().zip(lanes(cx, &redo, &list, filter, from, to).await) {
            got[i] = g;
        }
    }
    let each = urls.iter().zip(&got).map(|(url, g)| (cx.row(url), match g {
        Some(Ok((logs, _))) => LogsSaid::Read(logs.len()),
        Some(Err(r)) => LogsSaid::Refused(r.clone()),
        None => LogsSaid::Unwaited,
    })).collect();
    (judged(cx, got, places), each)
}

fn judged(cx: &Ctx, got: Vec<Option<Result<Read, Refusal>>>, places: Vec<String>) -> AgreedLogs {
    let mut read: Vec<(String, Vec<W>, Vec<Settling>)> = Vec::new();
    let mut refused: Vec<(String, Refusal)> = Vec::new();
    for (g, place) in got.into_iter().zip(places) {
        match g {
            Some(Ok((logs, out))) => read.push((place, logs, out)),
            Some(Err(r)) => refused.push((place, r)),
            None => {}
        }
    }
    let bytes: Vec<(&str, Vec<u8>)> = read.iter().map(|(p, l, _)| (p.as_str(), logs_bytes(l))).collect();
    let alike = crate::judge::alike_among(&bytes).map(|i| bytes[i].1.clone());
    if let Some(b) = alike {
        let kept: Vec<(String, Vec<W>, Vec<Settling>)> = read.into_iter().filter(|(_, l, _)| logs_bytes(l) == b).collect();
        settle(cx, &kept);
        let answered = kept.len();
        let by_index = kept.iter().any(|(_, _, o)| o.iter().any(|s| s.indexed));
        return AgreedLogs { answered, agreed: true, logs: kept.into_iter().next().map(|(_, l, _)| l).unwrap_or_default(), refused: Vec::new(), by_index };
    }
    let alike = read.iter().all(|(_, l, _)| settled::same_logs(l, &read[0].1));
    let agreed = distinct_places(read.iter().map(|(p, _, _)| p.as_str())) >= 2 && alike;
    if !read.is_empty() && alike {
        settle(cx, &read);
    }
    let by_index = read.first().is_some_and(|(_, _, o)| o.iter().any(|s| s.indexed));
    AgreedLogs { answered: read.len(), agreed, logs: read.into_iter().next().map(|(_, l, _)| l).unwrap_or_default(), refused, by_index }
}

fn settle(cx: &Ctx, read: &[(String, Vec<W>, Vec<Settling>)]) {
    let runs: Vec<Vec<Settling>> = read.iter().map(|(_, _, o)| o.clone()).collect();
    for (key, e, base) in settled::decided(&runs, &[]) {
        cx.keep_on(&key, &e, base);
    }
}

async fn lanes(cx: &Ctx, nodes: &[Node<'_>], list: &str, filter: &LogFilter, from: u64, to: u64) -> Vec<Option<Result<Read, Refusal>>> {
    let asks: Vec<Local<'_, Option<Result<Read, Refusal>>>> = nodes
        .iter()
        .map(|n| {
            let lane = Lane { cx, node: n.clone(), list };
            Box::pin(async move {
                let mut out = Vec::new();
                Some(lane.paged(filter, from, to, &mut out).await.map(|l| (l, out)))
            }) as Local<'_, _>
        })
        .collect();
    until_enough(
        &cx.port,
        asks,
        || None,
        |slots| {
            let read: Vec<(&str, Vec<u8>)> = nodes
                .iter()
                .zip(slots)
                .filter_map(|(n, g)| match g {
                    Some(Some(Ok((logs, _)))) => Some((n.place.as_str(), logs_bytes(logs))),
                    _ => None,
                })
                .collect();
            crate::judge::two_places_alike(&read) || read.iter().any(|(p, _)| cx.memory(|m| m.splits(p)))
        },
        |g| matches!(g, Some(Ok(_))),
    )
    .await
    .into_iter()
    .map(Option::flatten)
    .collect()
}

impl Lane<'_> {
    fn chain(&self) -> u64 {
        self.cx.chain()
    }

    fn unanswered(&self, asked: Asked) -> Refusal {
        Refusal { chain: self.chain(), asked }
    }

    fn refused(&self, method: &str, t: Trouble) -> Refusal {
        self.unanswered(match t {
            Trouble::Node(said) => Asked::Declined { method: method.to_string(), width: None, said },
            Trouble::Transport(broke) => Asked::Broke { method: method.to_string(), broke },
        })
    }

    fn hear(&self, words: &str) {
        self.cx.memory(|m| m.heard.insert(self.node.place.clone(), words.to_string()));
    }

    fn asks_nodes(&self, filter: &LogFilter) -> bool {
        !filter.addresses.is_empty() || self.cx.table.indexes.is_empty()
    }

    async fn paged(&self, filter: &LogFilter, from: u64, to: u64, out: &mut Vec<Settling>) -> Result<Vec<W>, Refusal> {
        if to < from {
            return Ok(Vec::new());
        }
        let groups = subject_groups(filter);
        if let [one] = groups.as_slice() {
            return self.one_group(one, from, to, out).await;
        }
        let mut parts = Vec::new();
        for g in &groups {
            parts.push(self.one_group(g, from, to, out).await?);
        }
        Ok(merged(parts))
    }

    async fn one_group(&self, filter: &LogFilter, from: u64, to: u64, out: &mut Vec<Settling>) -> Result<Vec<W>, Refusal> {
        if let Some(read) = self.by_index(filter, from, to, out).await {
            return read;
        }
        if !self.cx.keeps() {
            return self.asked(filter, from, to).await;
        }
        let key = Key { chain: self.chain(), nodes: self.list.to_string(), filter: filter_key(filter) };
        let held = match self.cx.entry(&key).filter(|e| e.from <= from) {
            Some(e) => self.rechecked(e).await,
            None => None,
        };
        let in_range = |l: &W| block_of(l).is_some_and(|b| (from..=to).contains(&b));
        let (mut logs, ask_from) = match &held {
            Some(e) => (e.logs.iter().filter(|l| in_range(l)).cloned().collect::<Vec<W>>(), from.max(e.settled.saturating_add(1))),
            None => (Vec::new(), from),
        };
        let fetched = if ask_from <= to { self.asked(filter, ask_from, to).await? } else { Vec::new() };
        logs.extend(fetched.iter().cloned());
        let settle_to = to.saturating_sub(settled::margin_of(self.chain()));
        let (base_from, base_logs, base_settled) = match &held {
            Some(e) => (e.from, e.logs.clone(), Some(e.settled)),
            None => (from, Vec::new(), None),
        };
        let carried = base_settled.is_none_or(|s| ask_from == s.saturating_add(1) && settle_to > s);
        let proposed = if carried && settle_to >= base_from {
            let mut kept = base_logs;
            let mut readable = true;
            for l in &fetched {
                match block_of(l) {
                    Some(b) if b <= settle_to => kept.push(l.clone()),
                    Some(_) => {}
                    None => readable = false,
                }
            }
            readable.then_some(Entry { from: base_from, settled: settle_to, logs: kept, single_source: true })
        } else {
            None
        };
        let base = held.as_ref().map(|e| (e.from, e.settled));
        out.push(Settling { key, entry: proposed, served_single: held.is_some_and(|e| e.single_source), base, indexed: false });
        Ok(logs)
    }

    async fn by_index(&self, filter: &LogFilter, from: u64, to: u64, out: &mut Vec<Settling>) -> Option<Result<Vec<W>, Refusal>> {
        let named = filter_key(filter);
        if self.cx.memory(|m| m.index_unread(self.chain(), &named)) {
            return None;
        }
        let first = self.cx.table.indexes.first()?;
        let key = Key { chain: self.chain(), nodes: crate::address::sayable(first), filter: named };
        let kept = match self.cx.entry(&key).filter(|e| e.from <= from) {
            Some(e) => self.rechecked(e).await,
            None => None,
        };
        let since = kept.as_ref().map_or(from, |e| from.max(e.settled.saturating_add(1)));
        let mut logs: Vec<W> = kept.iter().flat_map(|e| e.logs.iter()).filter(|l| block_of(l).is_some_and(|b| (from..=to).contains(&b))).cloned().collect();
        let (mut fresh, mut through) = (None, to);
        if since <= to {
            let got = self.from_index(filter, since, to, !self.asks_nodes(filter)).await?;
            through = got.through.min(to);
            let mut given = logs_to(&got.logs, through);
            match self.short_of(&given).await {
                Ok(None) => {}
                Ok(Some(head)) => {
                    through = head.max(since.saturating_sub(1));
                    given = logs_to(&given, through);
                }
                Err(r) => return Some(Err(r)),
            }
            logs.extend(given.iter().cloned());
            fresh = Some(given);
        }
        if through < to {
            match self.tail_of(filter, through.saturating_add(1).max(from), to).await {
                Ok(tail) => logs.extend(tail),
                Err(r) => return Some(Err(r)),
            }
        }
        let settle_to = through.saturating_sub(settled::margin_of(self.chain()));
        let base = kept.as_ref().map(|e| (e.from, e.settled));
        let entry = match (&fresh, self.cx.keeps()) {
            (Some(fresh), true) => {
                let (base_from, mut held) = kept.as_ref().map_or((from, Vec::new()), |e| (e.from, e.logs.clone()));
                let goes_on = kept.as_ref().is_none_or(|e| since == e.settled.saturating_add(1) && settle_to > e.settled);
                held.extend(logs_to(fresh, settle_to));
                (goes_on && settle_to >= base_from).then_some(Entry { from: base_from, settled: settle_to, logs: held, single_source: true })
            }
            _ => None,
        };
        out.push(Settling { key, entry, served_single: kept.is_some(), base, indexed: true });
        Some(Ok(logs))
    }

    async fn from_index(&self, filter: &LogFilter, from: u64, to: u64, waits: bool) -> Option<Rc<FromIndex>> {
        let from = self.cx.table.logs_from(&filter.addresses, from);
        if to < from {
            return None;
        }
        let key = (self.chain(), filter_key(filter), from);
        loop {
            match self.cx.memory(|m| m.indexed.get(&key).cloned()) {
                Some(Indexed::Read(r)) => return Some(r),
                Some(Indexed::Unread) => return None,
                Some(Indexed::Asking) => std::future::poll_fn(|_| match self.cx.memory(|m| matches!(m.indexed.get(&key), Some(Indexed::Asking))) {
                    true => std::task::Poll::Pending,
                    false => std::task::Poll::Ready(()),
                })
                .await,
                None => break,
            }
        }
        self.cx.memory(|m| m.indexed.insert(key.clone(), Indexed::Asking));
        let asking = Asking { cx: self.cx, key };
        let mut behind = false;
        for url in &self.cx.table.indexes {
            match self.index_read(url, filter, from, to, Some(if waits { to } else { from })).await {
                Ok(r) => return asking.read(r),
                Err(Unindexed::Missed("eth_blockNumber", IndexSaid::Behind { .. })) if waits => behind = true,
                Err(Unindexed::Missed(method, said)) => self.miss(url, method, said),
            }
        }
        if behind {
            return asking.read(FromIndex { logs: Vec::new(), through: from.saturating_sub(1) });
        }
        asking.land(Indexed::Unread);
        None
    }

    fn miss(&self, url: &str, method: &'static str, said: IndexSaid) {
        self.cx.memory(|m| m.miss(IndexMiss { chain: self.chain(), node: url.to_string(), method, said }));
    }

    async fn index_read(&self, url: &str, filter: &LogFilter, from: u64, to: u64, kept_from: Option<u64>) -> Result<FromIndex, Unindexed> {
        let said = |method: &'static str| move |t: Trouble| Unindexed::Missed(method, IndexSaid::Trouble(t));
        crate::address::parse(url).ok_or(Unindexed::Missed("", IndexSaid::Unopened))?;
        let index = Node::index(self.cx, url);
        let none = none();
        if !self.cx.memory(|m| m.answered(url, CHAIN_ID, &none)).is_some_and(|w| endpoint_serves(&w, self.chain())) {
            let served = index.raw(CHAIN_ID, &none, None).await.map_err(said(CHAIN_ID))?;
            if !endpoint_serves(&served, self.chain()) {
                return Err(Unindexed::Missed(CHAIN_ID, IndexSaid::OtherChain(crate::wire::write(&served))));
            }
            self.cx.memory(|m| m.note(url, CHAIN_ID, &none, &served));
        }
        let kept = kept_from.and_then(|least| self.cx.memory(|m| m.answered(url, "eth_blockNumber", &none)).and_then(|h| crate::tx::hex_qty(&h)).filter(|h| *h >= least));
        let head = match kept {
            Some(h) => h,
            None => {
                let told = index.raw("eth_blockNumber", &none, None).await.map_err(said("eth_blockNumber"))?;
                let h = crate::tx::hex_qty(&told).ok_or(Unindexed::Missed("eth_blockNumber", IndexSaid::NotNumber))?;
                self.cx.memory(|m| m.note(url, "eth_blockNumber", &none, &told));
                h
            }
        };
        if head < from {
            return Err(Unindexed::Missed("eth_blockNumber", IndexSaid::Behind { head }));
        }
        let end = to.min(head);
        let got = index.raw(GET_LOGS, &logs_question(filter, from, end), None).await.map_err(said(GET_LOGS))?;
        let logs = got.as_arr().ok_or(Unindexed::Missed(GET_LOGS, IndexSaid::NotLogs))?.to_vec();
        if logs.iter().any(|l| !block_of(l).is_some_and(|b| (from..=end).contains(&b))) {
            return Err(Unindexed::Missed(GET_LOGS, IndexSaid::NotLogs));
        }
        Ok(FromIndex { logs, through: end })
    }

    async fn short_of(&self, logs: &[W]) -> Result<Option<u64>, Refusal> {
        let Some(last) = logs.iter().filter_map(block_of).max() else { return Ok(None) };
        let head = self.node.head().await.map_err(|t| self.refused("eth_blockNumber", t))?;
        Ok((head < last).then_some(head))
    }

    async fn tail_of(&self, filter: &LogFilter, from: u64, to: u64) -> Result<Vec<W>, Refusal> {
        if self.asks_nodes(filter) {
            return self.asked(filter, from, to).await;
        }
        self.index_tail(filter, from, to).await
    }

    async fn index_tail(&self, filter: &LogFilter, from: u64, to: u64) -> Result<Vec<W>, Refusal> {
        let (mut at, mut logs) = (from, Vec::new());
        let mut pauses: Option<std::vec::IntoIter<Duration>> = None;
        let mut late = false;
        loop {
            let mut behind: Option<(String, u64)> = None;
            for url in &self.cx.table.indexes {
                match self.index_read(url, filter, at, to, None).await {
                    Ok(mut r) => {
                        let short = self.short_of(&r.logs).await?;
                        late = short.is_some();
                        if let Some(head) = short {
                            r.through = head;
                        }
                        logs.extend(logs_to(&r.logs, r.through));
                        if r.through >= to {
                            return Ok(logs);
                        }
                        at = at.max(r.through + 1);
                        behind = Some((url.clone(), r.through));
                        break;
                    }
                    Err(Unindexed::Missed("eth_blockNumber", IndexSaid::Behind { head })) => {
                        behind = Some((url.clone(), head));
                        break;
                    }
                    Err(Unindexed::Missed(method, said)) => self.miss(url, method, said),
                }
            }
            let Some((node, head)) = behind else { return Err(self.unanswered(Asked::NoAddress)) };
            match pauses.get_or_insert_with(|| index_tail_pauses(self.chain(), to.saturating_sub(head)).into_iter()).next() {
                Some(p) => after_a_beat(self.cx, p).await,
                None => {
                    if !late {
                        self.miss(&node, "eth_blockNumber", IndexSaid::Behind { head });
                    }
                    return Err(self.unanswered(Asked::NoAddress));
                }
            }
        }
    }

    async fn rechecked(&self, e: Entry) -> Option<Entry> {
        let mut blocks: Vec<(u64, String)> = e.logs.iter().filter_map(|l| Some((block_of(l)?, l.member("blockHash")?.as_str()?.to_ascii_lowercase()))).collect();
        blocks.sort();
        blocks.dedup();
        let Some(last) = blocks.last().map(|(n, _)| *n) else { return Some(e) };
        for (n, hash) in blocks.iter().rev() {
            let said = self.node.ask("eth_getBlockByNumber", &zikaron::json::Value::Arr(block_params(*n))).await.ok()?;
            if said.member("hash").and_then(W::as_str).is_some_and(|h| h.eq_ignore_ascii_case(hash)) {
                if *n == last {
                    return Some(e);
                }
                let logs = e.logs.iter().filter(|l| block_of(l).is_some_and(|b| b <= *n)).cloned().collect();
                return Some(Entry { settled: *n, logs, ..e });
            }
        }
        None
    }

    async fn asked(&self, filter: &LogFilter, from: u64, to: u64) -> Result<Vec<W>, Refusal> {
        if !self.asks_nodes(filter) {
            return Err(self.unanswered(Asked::NoAddress));
        }
        let from = self.cx.table.logs_from(&filter.addresses, from);
        if to < from {
            return Ok(Vec::new());
        }
        let span = span_of(from, to);
        let place = &self.node.place;
        let known = self.cx.page(|p| p.widths.get(place).copied()).filter(|w| *w < span);
        let (width, asked_before) = match known {
            Some(w) => (w, 0),
            None if self.cx.memory(|m| m.splits(place)) => (span.div_ceil(2), 1),
            None => {
                let q = logs_question(filter, from, to);
                return match self.node.ask_again_once(GET_LOGS, &q).await {
                    Ok(answered) => answered.as_arr().map(<[W]>::to_vec).ok_or_else(|| self.unanswered(Asked::NotLogs)),
                    Err(t) => Err(self.refused_whole(&q, t)),
                };
            }
        };
        self.cut_logs(filter, from, to, width, asked_before).await.map_err(|c| match c {
            Cut::Over { cap, said } => self.unanswered(Asked::OverAsks { cap, said }),
            Cut::NotLogs => self.unanswered(Asked::NotLogs),
            Cut::Refused(t) => self.refused(GET_LOGS, t),
        })
    }

    fn refused_whole(&self, q: &zikaron::json::Value, t: Trouble) -> Refusal {
        match t {
            Trouble::Node(said) if patience::class_of(&Trouble::Node(said.clone())) == Class::Other => {
                self.hear(&said);
                self.unanswered(Asked::Declined { method: GET_LOGS.to_string(), width: patience::log_blocks(GET_LOGS, q), said })
            }
            t => self.refused(GET_LOGS, t),
        }
    }

    async fn cut_logs(&self, filter: &LogFilter, from: u64, to: u64, width: u64, asked_before: u64) -> Result<Vec<W>, Cut> {
        let place = &self.node.place;
        let cap = self.cx.memory(|m| m.asks);
        let (mut width, mut used, mut at) = (width.max(1), asked_before, from);
        let mut said = self.cx.memory(|m| m.heard.get(place).cloned());
        let mut out = Vec::new();
        while at <= to {
            let left = span_of(at, to);
            if used.saturating_add(left.div_ceil(width)) > cap {
                return Err(Cut::Over { cap, said });
            }
            let end = at.saturating_add(width.min(left) - 1);
            used += 1;
            match self.node.ask(GET_LOGS, &logs_question(filter, at, end)).await {
                Ok(answered) => {
                    out.extend(answered.as_arr().map(<[W]>::to_vec).ok_or(Cut::NotLogs)?);
                    if end < to {
                        self.cx.page(|p| p.widths.insert(place.clone(), width));
                    }
                    if end == u64::MAX {
                        break;
                    }
                    at = end + 1;
                }
                Err(Trouble::Node(words)) if end > at && patience::class_of(&Trouble::Node(words.clone())) == Class::Other => {
                    self.hear(&words);
                    width = span_of(at, end).div_ceil(2);
                    said = Some(words);
                }
                Err(t) => return Err(Cut::Refused(t)),
            }
        }
        Ok(out)
    }
}

struct Asking<'a> {
    cx: &'a Ctx,
    key: (u64, String, u64),
}

impl Asking<'_> {
    fn read(self, r: FromIndex) -> Option<Rc<FromIndex>> {
        let r = Rc::new(r);
        self.land(Indexed::Read(r.clone()));
        Some(r)
    }

    fn land(self, as_read: Indexed) {
        self.cx.memory(|m| m.indexed.insert(self.key.clone(), as_read));
    }
}

impl Drop for Asking<'_> {
    fn drop(&mut self) {
        self.cx.memory(|m| {
            if matches!(m.indexed.get(&self.key), Some(Indexed::Asking)) {
                m.indexed.remove(&self.key);
            }
        });
        self.cx.port.stir();
    }
}
