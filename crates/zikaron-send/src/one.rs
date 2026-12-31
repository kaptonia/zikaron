use crate::node::{self, Endpoint, NodeAddr};
use crate::{gate, Code, Trouble, Why};
use zikaron::json::Value;
use zikaron_anchor::rpc;
use zikaron_anchor::send::Fees;

pub trait PlainSigner {
    fn from(&self) -> Option<[u8; 20]>;
    fn sign_plain(&self, chain: u64, to: [u8; 20], value: u128, data: &[u8], fees: Fees, nonce: u64) -> Result<(Vec<u8>, [u8; 32]), rpc::Trouble>;
    fn seal_at(&self, dir: &std::path::Path) -> Option<crate::sent::Seal>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub chain: u64,
    pub to: [u8; 20],
    pub value: u128,
    pub data: Vec<u8>,
    pub again: Again,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Again {
    Same,
    Another,
    Rest,
}

impl Call {
    pub fn transfer(chain: u64, to: [u8; 20], value: u128) -> Call {
        Call { chain, to, value, data: Vec::new(), again: Again::Another }
    }

    pub fn rest(chain: u64, to: [u8; 20], value: u128) -> Call {
        Call { again: Again::Rest, ..Call::transfer(chain, to, value) }
    }

    pub fn book(chain: u64, at: [u8; 20], call: zikaron_anchor::book::Call, who: &[u8; 20]) -> Call {
        let again = if call == zikaron_anchor::book::Call::Accede { Again::Same } else { Again::Another };
        Call { chain, to: at, value: 0, data: call.data(who), again }
    }

    pub fn notice(chain: u64, at: [u8; 20], entry: &[u8; 32], grant: &[u8; 32]) -> Call {
        Call { chain, to: at, value: 0, data: zikaron_anchor::revoke::calldata(entry, grant), again: Again::Same }
    }

    pub fn same_once_included(&self) -> bool {
        self.again == Again::Same
    }

    fn same_amount(&self, sent: u128, old: Fees, data: u128) -> bool {
        match self.again {
            Again::Rest => self.value <= sent.saturating_add(old.with_data(data).cap_wei()),
            Again::Same | Again::Another => self.value == sent,
        }
    }

    fn asked(&self, from: &[u8; 20]) -> Value {
        let mut m = vec![("from".to_string(), Value::Str(zikaron::hexfmt::encode(from))), ("to".to_string(), Value::Str(zikaron::hexfmt::encode(&self.to)))];
        if !self.data.is_empty() {
            m.insert(0, ("data".to_string(), Value::Str(zikaron::hexfmt::encode(&self.data))));
        }
        if self.value > 0 {
            m.push(("value".to_string(), Value::Str(format!("0x{:x}", self.value))));
        }
        Value::Obj(m)
    }
}

pub fn estimate(eps: &[Endpoint], from: &[u8; 20], call: &Call) -> Result<(u64, Fees), Trouble> {
    let _read = node::OneRead::open();
    use zikaron_anchor::send::NoGas;
    let asked = call.asked(from);
    node::ask_ahead(eps, call.chain, &|_, lowest, _| {
        let at = Value::Str(format!("0x{lowest:x}"));
        vec![
            ("eth_estimateGas", Value::Arr(vec![asked.clone(), at.clone()])),
            ("eth_getBlockByNumber", Value::Arr(vec![at, Value::Bool(false)])),
            ("eth_feeHistory", zikaron_anchor::send::tip_params(lowest)),
        ]
    });
    let (eps, left) = crate::batch::serving_eps(eps, call.chain)?;
    let eps = &eps;
    let gas = zikaron_anchor::send::estimate_gas(
        || node::head_block(eps, call.chain).map(|(h, _)| h).map_err(|t| (t, false)),
        |params| node::ask_call(eps, "eth_estimateGas", params).map(|r| r.value),
        asked,
        |(_, about): &(Trouble, bool)| !about,
    )
    .map_err(|no| match no {
        NoGas::Network((t, _)) => crate::batch::with_left(t, &left),
        NoGas::Refused((t, _)) => Trouble::new(Code::GasRefused, t.why),
        NoGas::NotText(v) => Trouble::new(Code::ChainShape, Why::GasNotText(format!("{v:?}"))),
        NoGas::Unreadable(h) => Trouble::new(Code::ChainShape, Why::GasNotQty(h)),
        NoGas::OverCap(n) => Trouble::text(Code::GasRefused, format!("{n} > {}", zikaron_anchor::send::GAS_MAX)),
    })?;
    let (fees, _) = node::fees(eps, call.chain);
    let fees = fees.with_estimate(gas);
    let data = crate::batch::data_fee(eps, &fees.draft(call.chain, call.to, call.value, &call.data))?;
    Ok((gas, fees.with_data(data)))
}

#[derive(Clone, Copy, Debug)]
pub enum Through<'a> {
    Gate(&'a gate::Pass),
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fell {
    pub tx: String,
    pub block: u64,
    pub status: u64,
    pub gas_used: Option<u64>,
}

pub fn send(through: Through, machine: &std::path::Path, urls: &[NodeAddr], call: &Call, signer: &dyn PlainSigner, fees: Fees, wait: std::time::Duration) -> Result<Fell, Trouble> {
    sending(through, machine, urls, call, signer, fees, wait, &mut |_| true)
}

pub fn as_sent(machine: &std::path::Path, call: &Call, signer: &dyn PlainSigner, tx: &str) -> Option<(Fees, u128)> {
    let dir = crate::sent::place(machine, call.chain, &signer.from()?, &call.to, &call.data);
    let raw = crate::sent::raw_of(&dir, &signer.seal_at(&dir)?, tx).ok()??;
    Some((Fees::of_raw(&raw)?, zikaron_anchor::send::value_of_raw(&raw)?))
}

#[derive(Debug)]
pub enum Stopped<E> {
    Send(Trouble),
    Unnoted(E),
}

#[allow(clippy::too_many_arguments)]
pub fn send_noted<E>(through: Through, machine: &std::path::Path, urls: &[NodeAddr], call: &Call, signer: &dyn PlainSigner, fees: Fees, wait: std::time::Duration, note: &dyn Fn(&str) -> Result<(), E>) -> Result<Fell, Stopped<E>> {
    let mut unnoted: Option<E> = None;
    let got = sending(through, machine, urls, call, signer, fees, wait, &mut |hash| match note(&zikaron::hexfmt::encode(hash)) {
        Ok(()) => true,
        Err(e) => {
            unnoted = Some(e);
            false
        }
    });
    match (got, unnoted) {
        (_, Some(e)) => Err(Stopped::Unnoted(e)),
        (Ok(f), None) => Ok(f),
        (Err(t), None) => Err(Stopped::Send(t)),
    }
}

#[allow(clippy::too_many_arguments)]
fn sending(through: Through, machine: &std::path::Path, urls: &[NodeAddr], call: &Call, signer: &dyn PlainSigner, fees: Fees, wait: std::time::Duration, noted: &mut dyn FnMut(&[u8; 32]) -> bool) -> Result<Fell, Trouble> {
    let unnoted = |hash: &[u8; 32]| Trouble::text(Code::NotIncluded, zikaron::hexfmt::encode(hash));
    let from = signer.from().ok_or_else(|| Trouble::new(Code::KeyMalformed, Why::NoAddress))?;
    let (urls, _) = crate::batch::serving_urls(urls, call.chain)?;
    let eps: Vec<Endpoint> = urls.iter().map(|u| Endpoint::at(call.chain, u.clone())).collect();
    let unread = |said: String| Trouble::new(Code::Unreachable, Why::Text(said));
    let dir = crate::sent::place(machine, call.chain, &from, &call.to, &call.data);
    let seal = signer.seal_at(&dir).ok_or_else(|| Trouble::new(Code::KeyMalformed, Why::NoAddress))?;
    let before = crate::sent::read(&dir, &seal).map_err(unread)?;
    let mut at_nonce: Option<u64> = None;
    if !before.is_empty() {
        match earlier(&urls, call.chain, &from, &before)? {
            zikaron_anchor::send::Earlier::Included { tx, status, block_number } if status != 1 || call.same_once_included() => return reverted_void(&dir, &seal, Ok(fell(&urls, &tx, status, block_number))),
            zikaron_anchor::send::Earlier::Included { .. } => crate::sent::void(&dir, &seal, &before).map_err(unread)?,
            zikaron_anchor::send::Earlier::Held { tx } => match stranded(&eps, &dir, &seal, call, &from, fees.data, &before, &tx)? {
                Some(nonce) => at_nonce = Some(nonce),
                None => {
                    if !noted(&tx) {
                        return Err(unnoted(&tx));
                    }
                    return reverted_void(&dir, &seal, confirmed(&urls, &tx, wait));
                }
            },
            zikaron_anchor::send::Earlier::Unread { tx, said } => return Err(Trouble::text(Code::Unreachable, format!("{} {said}", zikaron::hexfmt::encode(&tx)))),
            zikaron_anchor::send::Earlier::Unused { nonce } => at_nonce = Some(nonce),
            zikaron_anchor::send::Earlier::Void => crate::sent::void(&dir, &seal, &before).map_err(unread)?,
        }
    }
    let own = || {
        let mut own = crate::sent::own(machine, call.chain, &from, &|d| signer.seal_at(d));
        if let Through::Gate(pass) = through {
            own.extend(pass.out().iter().cloned());
        }
        own
    };
    if let Some(gap) = at_nonce.and_then(|n| zikaron_anchor::nonce::gap(&eps, call.chain, &from, &own(), n)) {
        return Err(gap.trouble());
    }
    let held = match at_nonce {
        Some(n) => crate::sent::raw_at(&dir, &seal, n).map_err(unread)?.and_then(|raw| Some((zikaron_anchor::send::Fees::of_raw(&raw)?, raw))),
        None => None,
    };
    let top = match at_nonce {
        Some(n) => crate::sent::highest_at(&dir, &seal, n).map_err(unread)?,
        None => None,
    };
    let as_given = fees.cap_wei().saturating_add(call.value);
    let (again, value, same) = match held {
        Some((old, raw)) => match zikaron_anchor::send::value_of_raw(&raw).filter(|sent| call.same_amount(*sent, old, fees.data)) {
            None => (Fees { gas_limit: fees.gas_limit, ..Fees::replacing(top.unwrap_or(old), fees) }, call.value, None),
            Some(sent) => match zikaron_anchor::send::again(old, node::fee_reading(&eps, call.chain).base, Some(zikaron_anchor::send::estimate_within(fees.gas_limit)), fees) {
                zikaron_anchor::send::Again::Same(old) => (old, sent, Some(raw)),
                zikaron_anchor::send::Again::Anew(raised) => (Fees { gas_limit: raised.gas_limit, ..Fees::replacing(top.unwrap_or(old), fees) }, call.value, None),
            },
        },
        None => (fees, call.value, None),
    };
    let need = again.cap_wei().saturating_add(value);
    let (have, _) = node::balance(&eps, call.chain, &from)?;
    let have = node::caught_up(&eps, call.chain, &from, have, need);
    let whole = top.filter(|_| need > have && call.again == Again::Rest).and_then(|top| emptied(have, top, fees, call.value));
    let (fees, value, need, same) = match whole {
        Some((raised, less)) => (raised, less, raised.cap_wei().saturating_add(less), None),
        None if need > have && as_given <= have => (fees, call.value, as_given, None),
        None => (again, call.value, need, same),
    };
    crate::batch::funds_check(need, have)?;
    if let Some(raw) = same {
        let hash = zikaron::cryptox::keccak256(&raw);
        if !noted(&hash) {
            return Err(unnoted(&hash));
        }
        let held = match handed(&urls, call.chain, &raw, &hash) {
            Err(t) if node::already_held(&t) => Ok(()),
            other => other,
        };
        return held.and_then(|()| reverted_void(&dir, &seal, confirmed(&urls, &hash, wait)));
    }
    let nonce = match at_nonce {
        Some(n) => n,
        None => zikaron_anchor::nonce::next(&eps, call.chain, &from, &own())?,
    };
    let (raw, hash) = signer.sign_plain(call.chain, call.to, value, &call.data, fees, nonce).map_err(|t| node::said_trouble(urls.first().map(NodeAddr::for_transport).unwrap_or_default(), &t))?;
    crate::sent::land(&dir, &seal, nonce, &hash, Some(&raw)).map_err(unread)?;
    if !noted(&hash) {
        return Err(unnoted(&hash));
    }
    let in_the_way = before.iter().rev().find(|(n, _)| Some(*n) == at_nonce).map(|(_, tx)| zikaron::hexfmt::encode(tx));
    handed(&urls, call.chain, &raw, &hash).map_err(|t| match in_the_way {
        Some(tx) if t.code == Code::Underpriced => Trouble { why: Why::InTheWay { tx, why: Box::new(t.why) }, ..t },
        _ => t,
    })?;
    reverted_void(&dir, &seal, confirmed(&urls, &hash, wait))
}

fn emptied(have: u128, top: Fees, now: Fees, asked: u128) -> Option<(Fees, u128)> {
    let raised = Fees { gas_limit: now.gas_limit, ..Fees::replacing(top, now) };
    let left = have.checked_sub(raised.emptying().cap_wei())?.min(asked);
    (left > 0).then_some((raised, left))
}

#[allow(clippy::too_many_arguments)]
fn stranded(eps: &[Endpoint], dir: &std::path::Path, seal: &crate::sent::Seal, call: &Call, from: &[u8; 20], data: u128, before: &[(u64, [u8; 32])], tx: &[u8; 32]) -> Result<Option<u64>, Trouble> {
    if call.again != Again::Rest {
        return Ok(None);
    }
    let raw = crate::sent::raw_of(dir, seal, &zikaron::hexfmt::encode(tx)).map_err(|said| Trouble::new(Code::Unreachable, Why::Text(said)))?;
    let sent = raw.as_deref().and_then(|r| Some((Fees::of_raw(r)?, zikaron_anchor::send::value_of_raw(r)?)));
    let Some((fees, value)) = sent else { return Ok(None) };
    let (have, _) = node::balance(eps, call.chain, from)?;
    let owed = fees.with_data(data).cap_wei().saturating_add(value);
    Ok(before.iter().find(|(_, h)| h == tx).map(|(n, _)| *n).filter(|_| have >= value && owed > have))
}

fn handed(urls: &[NodeAddr], chain: u64, raw: &[u8], hash: &[u8; 32]) -> Result<(), Trouble> {
    let mut last: Option<Trouble> = None;
    for u in urls {
        let Some(mut ep) = node::endpoint_at(u.for_transport()) else { continue };
        match zikaron_anchor::send::submit(ep.as_mut(), raw, hash) {
            Ok(()) => return Ok(()),
            Err(e) => {
                let t = node::said_trouble(u.for_transport(), &e);
                if node::already_taken(&t) && node::tx_known(urls, chain, hash) {
                    return Ok(());
                }
                if node::next_after(&t) == node::Next::Stop {
                    return Err(t);
                }
                last = Some(t);
            }
        }
    }
    if node::tx_known(urls, chain, hash) {
        return Ok(());
    }
    Err(last.unwrap_or_else(|| Trouble::new(Code::Unreachable, Why::NoNodes)))
}

fn earlier(urls: &[NodeAddr], chain: u64, from: &[u8; 20], before: &[(u64, [u8; 32])]) -> Result<zikaron_anchor::send::Earlier, Trouble> {
    use zikaron_anchor::send::{Confirm, Earlier};
    let last = before.last().map(|(_, h)| *h).unwrap_or([0u8; 32]);
    let unread = |said: String| Earlier::Unread { tx: last, said };
    if urls.is_empty() {
        return Err(Trouble::new(Code::Unreachable, Why::NoNodes));
    }
    let mut out: Vec<[u8; 32]> = Vec::new();
    for (_, h) in before {
        match look(urls, h, std::time::Duration::ZERO, &[]) {
            Confirm::Included { status, block_number } => return Ok(Earlier::Included { tx: *h, status, block_number }),
            Confirm::Split { .. } => out.push(*h),
            Confirm::NotYet => {}
            Confirm::Unreachable(e) => return Ok(unread(format!("eth_getTransactionReceipt {e}"))),
        }
    }
    if let Some(h) = out.last() {
        return Ok(Earlier::Held { tx: *h });
    }
    let txs: Vec<String> = before.iter().map(|(_, h)| zikaron::hexfmt::encode(h)).collect();
    if let node::AsHeld::Held(v) = crate::batch::latest_held(&txs, |t| node::tx_as_held(urls, chain, t)) {
        let held = v.member("hash").and_then(Value::as_str).and_then(|t| before.iter().find(|(_, h)| zikaron::hexfmt::encode(h).eq_ignore_ascii_case(t))).map_or(last, |(_, h)| *h);
        return Ok(Earlier::Held { tx: held });
    }
    let mine = before.iter().map(|(n, _)| *n).max().unwrap_or(0);
    let (on_chain, none) = match crate::batch::void_read(urls, chain, from, &txs, Some(mine)) {
        Ok(read) => read,
        Err(code) => return Ok(unread(format!("eth_getTransactionCount {code:?}"))),
    };
    Ok(match zikaron_anchor::send::unheld(on_chain, mine, || none) {
        zikaron_anchor::send::Unheld::Void => Earlier::Void,
        zikaron_anchor::send::Unheld::Unused => Earlier::Unused { nonce: mine },
        zikaron_anchor::send::Unheld::Wait if on_chain.is_none() => unread("eth_getTransactionCount".into()),
        zikaron_anchor::send::Unheld::Wait => Earlier::Held { tx: last },
    })
}

fn look(urls: &[NodeAddr], hash: &[u8; 32], wait: std::time::Duration, backoff: &[std::time::Duration]) -> zikaron_anchor::send::Confirm {
    let mut opened: Vec<Box<dyn rpc::Endpoint + Send>> = urls.iter().filter_map(|u| node::endpoint_at(u.for_transport())).collect();
    let mut refs: Vec<&mut dyn rpc::Endpoint> = opened.iter_mut().map(|b| b.as_mut() as &mut dyn rpc::Endpoint).collect();
    zikaron_anchor::send::confirm_each(&mut refs, hash, wait, backoff)
}

fn reverted_void(dir: &std::path::Path, seal: &crate::sent::Seal, f: Result<Fell, Trouble>) -> Result<Fell, Trouble> {
    if matches!(&f, Ok(x) if x.status != 1) {
        let _ = crate::sent::read(dir, seal).and_then(|held| crate::sent::void(dir, seal, &held));
    }
    f
}

fn confirmed(urls: &[NodeAddr], hash: &[u8; 32], wait: std::time::Duration) -> Result<Fell, Trouble> {
    match look(urls, hash, wait, &node::SEND_BACKOFF) {
        zikaron_anchor::send::Confirm::Included { status, block_number } => Ok(fell(urls, hash, status, block_number)),
        _ => Err(Trouble::text(Code::NotIncluded, zikaron::hexfmt::encode(hash))),
    }
}

fn fell(urls: &[NodeAddr], hash: &[u8; 32], status: u64, block: u64) -> Fell {
    let tx = zikaron::hexfmt::encode(hash);
    let gas_used = urls.iter().find_map(|u| {
        let mut ep = node::endpoint_at(u.for_transport())?;
        let w = zikaron_anchor::patience::ask(ep.as_mut(), "eth_getTransactionReceipt", &Value::Arr(vec![Value::Str(tx.clone())])).ok()?;
        w.member("gasUsed").and_then(|g| g.as_str()).and_then(node::wei).and_then(|n| u64::try_from(n).ok())
    });
    Fell { tx, block, status, gas_used }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zikaron_anchor::send::Earlier;

    fn node(answer: impl Fn(&str, &str) -> String + Send + Sync + 'static) -> NodeAddr {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let url = format!("http://{}", l.local_addr().expect("addr"));
        let answer = std::sync::Arc::new(answer);
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let answer = answer.clone();
                std::thread::spawn(move || {
                    let mut s = s;
                    let mut raw = Vec::new();
                    let mut buf = [0u8; 4096];
                    let body = loop {
                        match s.read(&mut buf) {
                            Ok(0) | Err(_) => return,
                            Ok(n) => raw.extend_from_slice(&buf[..n]),
                        }
                        let text = String::from_utf8_lossy(&raw).to_string();
                        if let Some(i) = text.find("\r\n\r\n") {
                            let len: usize = text[..i].lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse().ok())).unwrap_or(0);
                            if raw.len() >= i + 4 + len {
                                break text[i + 4..].to_string();
                            }
                        }
                    };
                    let method = body.split("\"method\":\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string();
                    let id = body.split("\"id\":").nth(1).and_then(|r| r.split([',', '}']).next()).unwrap_or("1").trim().to_string();
                    let member = if method == "eth_chainId" { r#""result":"0x7a69""#.to_string() } else { answer(&method, &body) };
                    let body = format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",{member}}}");
                    let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
                });
            }
        });
        NodeAddr::new(url)
    }

    fn dead() -> NodeAddr {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let url = format!("http://{}", l.local_addr().expect("addr"));
        drop(l);
        NodeAddr::new(url)
    }

    const TX: [u8; 32] = [0xab; 32];

    fn says(receipt: &'static str, held: &'static str, nonce: &'static str) -> impl Fn(&str, &str) -> String + Send + Sync + 'static {
        move |method, _| {
            let result = match method {
                "eth_getTransactionReceipt" => receipt,
                "eth_getTransactionByHash" => held,
                "eth_getTransactionCount" => nonce,
                _ => "null",
            };
            match result {
                "refused" => r#""error":{"code":-32000,"message":"unavailable"}"#.to_string(),
                r => format!("\"result\":{r}"),
            }
        }
    }

    const LANDED: &str = r#"{"blockHash":"0x1111111111111111111111111111111111111111111111111111111111111111","blockNumber":"0x10","status":"0x1"}"#;
    const POOLED: &str = r#"{"blockHash":null,"blockNumber":null,"hash":"0xabababababababababababababababababababababababababababababababab","input":"0x"}"#;

    #[test]
    fn the_send_before_is_read_at_every_node_when_the_first_does_not_answer() {
        crate::node::forget_serving();
        let urls = vec![dead(), node(says(LANDED, "null", "\"0x6\""))];
        assert_eq!(earlier(&urls, 31337, &[0x22; 20], &[(5, TX)]).expect("read"), Earlier::Included { tx: TX, status: 1, block_number: 0x10 }, "a key change whose first node is down: the one before is read where it answers, never refused as no node answering");
    }

    #[test]
    fn a_first_node_behind_does_not_read_a_landed_send_as_unused() {
        crate::node::forget_serving();
        let urls = vec![node(says("null", "null", "\"0x5\"")), node(says(LANDED, POOLED, "\"0x6\"")), node(says(LANDED, POOLED, "\"0x6\""))];
        assert_eq!(earlier(&urls, 31337, &[0x22; 20], &[(5, TX)]).expect("read"), Earlier::Included { tx: TX, status: 1, block_number: 0x10 }, "a gas top-up whose first node is behind: two nodes give the receipt, nothing is signed again");
    }

    #[test]
    fn a_table_of_one_reads_the_send_before_as_its_node_says() {
        crate::node::forget_serving();
        let at = |receipt: &'static str, held: &'static str, nonce: &'static str| earlier(&[node(says(receipt, held, nonce))], 31337, &[0x22; 20], &[(5, TX)]).expect("read");
        assert_eq!(at(LANDED, "null", "\"0x6\""), Earlier::Included { tx: TX, status: 1, block_number: 0x10 });
        assert_eq!(at("null", POOLED, "\"0x5\""), Earlier::Held { tx: TX });
        assert_eq!(at("null", "null", "\"0x6\""), Earlier::Void, "its nonce taken by another");
        assert_eq!(at("null", "null", "\"0x5\""), Earlier::Unused { nonce: 5 });
        assert!(matches!(at("refused", "refused", "refused"), Earlier::Unread { tx: TX, .. }), "nothing read: nothing signed");
    }

    struct Key([u8; 32]);

    impl PlainSigner for Key {
        fn from(&self) -> Option<[u8; 20]> {
            zikaron::cryptox::address_of_privkey(&self.0)
        }
        fn sign_plain(&self, chain: u64, to: [u8; 20], value: u128, data: &[u8], fees: Fees, nonce: u64) -> Result<(Vec<u8>, [u8; 32]), rpc::Trouble> {
            zikaron_anchor::send::sign_plain(&self.0, chain, to, value, data, fees, nonce)
        }
        fn seal_at(&self, dir: &std::path::Path) -> Option<crate::sent::Seal> {
            Some(crate::sent::Seal::of(&self.0, dir))
        }
    }

    #[test]
    fn a_single_send_run_again_hands_over_the_same_bytes_for_the_same_amount_and_replaces_them_for_another() {
        crate::node::forget_serving();
        let raws: std::sync::Arc<std::sync::Mutex<Vec<String>>> = Default::default();
        let kept = raws.clone();
        let url = node(move |method, body| match method {
            "eth_blockNumber" => r#""result":"0x40""#.into(),
            "eth_getBlockByNumber" => r#""result":{"baseFeePerGas":"0x35a4e900","number":"0x40","timestamp":"0x64"}"#.into(),
            "eth_getBalance" => r#""result":"0xde0b6b3a7640000""#.into(),
            "eth_getTransactionCount" => r#""result":"0x5""#.into(),
            "eth_sendRawTransaction" => {
                let raw = body.split("\"params\":[\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string();
                let first = kept.lock().unwrap().is_empty();
                kept.lock().unwrap().push(raw.clone());
                if first { r#""error":{"code":-32000,"message":"insufficient funds for gas"}"#.into() } else { format!("\"result\":\"{}\"", zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(&zikaron::hexfmt::decode(&raw).unwrap_or_default()))) }
            }
            _ => r#""result":null"#.into(),
        });
        let machine = std::env::temp_dir().join(format!("zk-one-again-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&machine);
        std::fs::create_dir_all(&machine).expect("a machine folder");
        let fees = |max: u64| Fees { max_fee: max, priority: 100_000_000, gas_limit: 31_500, from_chain: true, data: 0 };
        let go = |call: &Call, max: u64| {
            let _ = send(Through::Folder, &machine, std::slice::from_ref(&url), call, &Key([7; 32]), fees(max), std::time::Duration::ZERO);
            raws.lock().unwrap().clone()
        };
        let cells = |raw: &str| {
            let raw = zikaron::hexfmt::decode(raw).expect("hex");
            (Fees::of_raw(&raw).expect("fees").max_fee, zikaron_anchor::send::value_of_raw(&raw).expect("a value"))
        };
        go(&Call::transfer(31337, [0x22; 20], 5_000), 2_100_000_000);
        let got = go(&Call::transfer(31337, [0x22; 20], 5_000), 1_900_000_000);
        assert!(got.len() == 2 && got[0] == got[1], "victim: one who presses send again and pays for a second transaction, or is refused as underpriced: {got:?}");
        let got = go(&Call::transfer(31337, [0x22; 20], 7_000), 1_900_000_000);
        assert_eq!((got.len(), cells(&got[2])), (3, (2_310_000_000, 7_000)), "victim: one who sends another amount and whose earlier one goes out instead");
        let got = go(&Call::rest(31337, [0x22; 20], 6_990), 1_900_000_000);
        assert!(got.len() == 4 && got[3] == got[2], "the rest of a balance is the same send whatever the fee left of it: {got:?}");
        let _ = std::fs::remove_dir_all(&machine);
    }

    #[test]
    fn the_rest_of_a_balance_is_replaced_once_its_bytes_cannot_be_paid_or_the_balance_grew_and_is_told_at_what_it_sent() {
        crate::node::forget_serving();
        let raws: std::sync::Arc<std::sync::Mutex<Vec<String>>> = Default::default();
        let cap = 2_100_000_000u128 * 31_500;
        let holds = std::sync::Arc::new(std::sync::Mutex::new(5_000_000u128 + cap + 10_000));
        let (kept, have) = (raws.clone(), holds.clone());
        let url = node(move |method, body| match method {
            "eth_blockNumber" => r#""result":"0x40""#.into(),
            "eth_getBlockByNumber" => r#""result":{"baseFeePerGas":"0x3b9aca00","number":"0x40","timestamp":"0x64"}"#.into(),
            "eth_getBalance" => format!("\"result\":\"0x{:x}\"", *have.lock().unwrap()),
            "eth_getTransactionCount" => r#""result":"0x5""#.into(),
            "eth_sendRawTransaction" => {
                kept.lock().unwrap().push(body.split("\"params\":[\"").nth(1).and_then(|r| r.split('"').next()).unwrap_or("").to_string());
                r#""error":{"code":-32000,"message":"insufficient funds for gas"}"#.into()
            }
            _ => r#""result":null"#.into(),
        });
        let machine = std::env::temp_dir().join(format!("zk-one-rest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&machine);
        std::fs::create_dir_all(&machine).expect("a machine folder");
        let key = Key([7; 32]);
        let go = |value: u128, data: u128| {
            let call = Call::rest(31337, [0x22; 20], value);
            let fees = Fees { max_fee: 2_100_000_000, priority: 100_000_000, gas_limit: 31_500, from_chain: true, data };
            let told = send(Through::Folder, &machine, std::slice::from_ref(&url), &call, &key, fees, std::time::Duration::ZERO).map_err(|t| t.code);
            let raws = raws.lock().unwrap().clone();
            let last = zikaron::hexfmt::decode(raws.last().expect("one went out")).expect("hex");
            let list = zikaron_anchor::rlp::decode_all(&last[1..]).expect("a list");
            let nonce = list.list().and_then(|l| l.get(1)).and_then(|n| n.u64());
            let tx = zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(&last));
            (told, raws.len(), nonce, as_sent(&machine, &call, &key, &tx).map(|(f, v)| (f.gas_limit, v)))
        };
        assert_eq!(go(5_000_000, 10_000), (Err(Code::InsufficientFunds), 1, Some(5), Some((31_500, 5_000_000))));
        assert_eq!(go(4_990_000, 20_000), (Err(Code::InsufficientFunds), 2, Some(5), Some((31_500, 4_990_000))), "victim: one moving the rest of an old key on a chain that charges for data, refused as short for as long as that charge stays above what it was");
        assert_eq!(go(4_980_000, 15_000), (Err(Code::InsufficientFunds), 3, Some(5), Some((31_500, 4_990_000))), "the fee moved it: the same bytes, told at the amount in them; victim: one told an amount the chain does not show");
        *holds.lock().unwrap() += 10 * cap;
        let raised = cap * 11 / 10;
        assert_eq!(go(4_980_000 + 10 * cap, 20_000), (Err(Code::InsufficientFunds), 4, Some(5), Some((31_500, 5_010_000 + 11 * cap - raised - 40_000))), "all that is held now, less a price that replaces the one before and room for the data charge; victim: one who funded the old key between, told all of it moved while the earlier amount went");
        let _ = std::fs::remove_dir_all(&machine);
    }

    struct Pool {
        balance: u128,
        data: u128,
        shows: bool,
        held: Option<(Fees, u128, String)>,
        came: Vec<(Fees, u128)>,
    }

    impl Pool {
        fn paid(&self, fees: Fees, value: u128) -> bool {
            fees.with_data(self.data).cap_wei() + value <= self.balance
        }

        fn take(&mut self, raw: &[u8]) -> String {
            let (fees, value) = (Fees::of_raw(raw).expect("fees"), zikaron_anchor::send::value_of_raw(raw).expect("a value"));
            self.came.push((fees, value));
            let refused = |m: &str| format!(r#""error":{{"code":-32000,"message":"{m}"}}"#);
            let tenth_more = |new: u64, old: u64| u128::from(new) * 10 >= u128::from(old) * 11;
            match &self.held {
                Some((old, _, _)) if !tenth_more(fees.max_fee, old.max_fee) || !tenth_more(fees.priority, old.priority) => refused("replacement transaction underpriced"),
                _ if !self.paid(fees, value) => refused("insufficient funds for gas * price + value"),
                _ => {
                    let hash = zikaron::hexfmt::encode(&zikaron::cryptox::keccak256(raw));
                    self.held = Some((fees, value, hash.clone()));
                    format!("\"result\":\"{hash}\"")
                }
            }
        }
    }

    type Shared = std::sync::Arc<std::sync::Mutex<Pool>>;

    fn sequencer(pool: Shared) -> NodeAddr {
        node(move |method, body| {
            let mut p = pool.lock().unwrap();
            match method {
                "eth_blockNumber" => r#""result":"0x40""#.into(),
                "eth_getBlockByNumber" => r#""result":{"baseFeePerGas":"0x3b9aca00","number":"0x40","timestamp":"0x64"}"#.into(),
                "eth_getBalance" => format!("\"result\":\"0x{:x}\"", p.balance),
                "eth_getTransactionCount" => r#""result":"0x5""#.into(),
                "eth_getTransactionByHash" if p.shows && p.held.as_ref().is_some_and(|(_, _, h)| body.contains(h.as_str())) => format!(r#""result":{{"blockHash":null,"blockNumber":null,"hash":"{}","input":"0x"}}"#, p.held.as_ref().map(|(_, _, h)| h.clone()).unwrap_or_default()),
                "eth_sendRawTransaction" => {
                    let raw = body.split("\"params\":[\"").nth(1).and_then(|r| r.split('"').next()).and_then(zikaron::hexfmt::decode).unwrap_or_default();
                    p.take(&raw)
                }
                _ => r#""result":null"#.into(),
            }
        })
    }

    const HELD: u128 = 1_000_000_000_000_000;

    fn emptying(tag: &str, shows: bool, steps: impl FnOnce(&Shared, &dyn Fn(u64, u128) -> Result<Fell, Trouble>)) {
        crate::node::forget_serving();
        let pool: Shared = std::sync::Arc::new(std::sync::Mutex::new(Pool { balance: HELD, data: 1_000_000, shows, held: None, came: Vec::new() }));
        let url = sequencer(pool.clone());
        let machine = std::env::temp_dir().join(format!("zk-one-empty-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&machine);
        std::fs::create_dir_all(&machine).expect("a machine folder");
        let go = |max_fee: u64, data: u128| {
            let fees = Fees { max_fee, priority: 100_000_000, gas_limit: 31_500, from_chain: true, data };
            let call = Call::rest(31337, [0x22; 20], HELD - fees.cap_wei());
            send(Through::Folder, &machine, std::slice::from_ref(&url), &call, &Key([7; 32]), fees, std::time::Duration::ZERO)
        };
        steps(&pool, &go);
        let _ = std::fs::remove_dir_all(&machine);
    }

    #[test]
    fn a_balance_moved_whole_that_the_risen_data_charge_strands_is_replaced_by_the_next_run() {
        for shows in [false, true] {
            emptying(if shows { "shown" } else { "unshown" }, shows, |pool, go| {
                assert_eq!(go(2_100_000_000, 1_000_000).err().map(|t| t.code), Some(Code::NotIncluded), "taken, and in no block");
                pool.lock().unwrap().data = 2_100_000;
                assert_eq!(go(2_100_000_000, 2_100_000).err().map(|t| t.code), Some(Code::NotIncluded), "shown {shows}; victim: one who emptied a balance on Base and whose transaction hangs: every run after it is refused as underpriced");
                let p = pool.lock().unwrap();
                let ((first, whole), (now, less)) = (p.came[0], p.came[1]);
                assert_eq!(p.came.len(), 2, "one more, and the pool took it");
                assert!(now.max_fee * 10 >= first.max_fee * 11 && now.priority * 10 >= first.priority * 11 && less < whole, "{now:?} {less}");
                assert!(p.paid(now, less) && whole - less < whole / 100, "all but the fee still goes");
            });
        }
    }

    #[test]
    fn a_node_that_still_holds_a_balance_moved_whole_it_can_be_paid_is_waited_on() {
        emptying("waits", true, |pool, go| {
            assert!(go(2_100_000_000, 1_000_000).is_err());
            assert_eq!(go(2_100_000_000, 900_000).err().map(|t| t.code), Some(Code::NotIncluded));
            assert_eq!(pool.lock().unwrap().came.len(), 1, "only slow: nothing else is signed");
        });
    }

    #[test]
    fn a_price_too_low_to_replace_says_which_one_is_in_the_way() {
        emptying("in-the-way", false, |pool, go| {
            assert!(go(2_100_000_000, 1_000_000).is_err());
            let first = pool.lock().unwrap().held.clone().expect("taken");
            pool.lock().unwrap().held = Some((Fees { max_fee: 100_000_000_000, ..first.0 }, first.1, first.2.clone()));
            pool.lock().unwrap().data = 2_100_000;
            let t = go(2_100_000_000, 2_100_000).expect_err("another program's higher one holds the place");
            assert!(t.code == Code::Underpriced && matches!(&t.why, Why::InTheWay { tx, .. } if *tx == first.2), "victim: one told only the node's words, who tries the same thing again and again: {t:?}");
            assert_eq!(go(2_100_000_000, 2_100_000).err().map(|t| t.code), Some(Code::Underpriced));
            {
                let mut p = pool.lock().unwrap();
                assert!(p.came.len() == 3 && p.came[1] == p.came[2], "the run after it hands the same again and raises nothing: the words promise no higher price; victim: one who keeps trying for it");
                p.held = None;
            }
            assert_eq!(go(2_100_000_000, 2_100_000).err().map(|t| t.code), Some(Code::NotIncluded), "the one in the way dropped: the same is taken, as the words say");
            let p = pool.lock().unwrap();
            assert!(p.came.len() == 4 && p.came[3] == p.came[1]);
        });
    }

    #[test]
    fn runs_already_refused_as_underpriced_do_not_hide_the_one_in_the_way() {
        emptying("refused", false, |pool, go| {
            assert!(go(3_000_000_000, 1_000_000).is_err());
            pool.lock().unwrap().data = 2_100_000;
            let dir = std::env::temp_dir().join(format!("zk-one-empty-refused-{}", std::process::id()));
            let at = crate::sent::place(&dir, 31337, &Key([7; 32]).from().expect("an address"), &[0x22; 20], &[]);
            let lower = Fees { max_fee: 2_100_000_000, priority: 100_000_000, gas_limit: 31_500, from_chain: true, data: 0 };
            let (raw, hash) = Key([7; 32]).sign_plain(31337, [0x22; 20], 5, &[], lower, 5).expect("signed");
            crate::sent::land(&at, &Key([7; 32]).seal_at(&at).expect("a seal"), 5, &hash, Some(&raw)).expect("on record, refused");
            assert_eq!(go(2_100_000_000, 2_100_000).err().map(|t| t.code), Some(Code::NotIncluded), "victim: one already stuck, whose refused runs are on record after the one that hangs");
            assert_eq!(pool.lock().unwrap().came.len(), 2);
        });
    }

    #[test]
    fn a_node_that_says_it_already_holds_a_single_send_is_taken_on_its_word_only_when_it_goes_again() {
        crate::node::forget_serving();
        let url = node(|method, _| match method {
            "eth_blockNumber" => r#""result":"0x40""#.into(),
            "eth_getBlockByNumber" => r#""result":{"baseFeePerGas":"0x3b9aca00","number":"0x40","timestamp":"0x64"}"#.into(),
            "eth_getBalance" => r#""result":"0xde0b6b3a7640000""#.into(),
            "eth_getTransactionCount" => r#""result":"0x5""#.into(),
            "eth_sendRawTransaction" => r#""error":{"code":-32000,"message":"already known"}"#.into(),
            _ => r#""result":null"#.into(),
        });
        let machine = std::env::temp_dir().join(format!("zk-one-known-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&machine);
        std::fs::create_dir_all(&machine).expect("a machine folder");
        let fees = Fees { max_fee: 2_100_000_000, priority: 100_000_000, gas_limit: 31_500, from_chain: true, data: 0 };
        let go = || send(Through::Folder, &machine, std::slice::from_ref(&url), &Call::transfer(31337, [0x22; 20], 5_000), &Key([7; 32]), fees, std::time::Duration::ZERO).map_err(|t| t.code);
        assert_eq!(go(), Err(Code::AlreadyPending), "the first time, no node showing it: said as the node said it; victim: one told a transaction just signed is out when it is not");
        assert_eq!(go(), Err(Code::NotIncluded), "the same bytes again: it holds them, waited on");
        let _ = std::fs::remove_dir_all(&machine);
    }

    #[test]
    fn a_landed_transfer_is_not_the_next_one() {
        assert!(!Call::transfer(1, [0x22; 20], 5).same_once_included(), "a payment each time");
        assert!(!Call::book(1, [0x33; 20], zikaron_anchor::book::Call::Declare, &[0x44; 20]).same_once_included(), "a declaration names the pending key again");
        assert!(Call::book(1, [0x33; 20], zikaron_anchor::book::Call::Accede, &[0x44; 20]).same_once_included(), "the seat is taken once");
        assert!(Call::notice(1, [0x55; 20], &[1; 32], &[2; 32]).same_once_included(), "a notice is kept once done");
    }
}
