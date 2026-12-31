use crate::node::Endpoint;
use crate::{Code, End, Facts, Trouble, Why};
use std::path::PathBuf;
use zikaron_anchor::nonce::Own;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exit {
    Send,
    Kit,
    GrantFile,
    Mirror,
    Badge,
}

impl Exit {
    pub const ALL: [Exit; 5] = [Exit::Send, Exit::Kit, Exit::GrantFile, Exit::Mirror, Exit::Badge];
}

pub trait Held: Facts {
    type Fail: From<Trouble>;
    fn pile(&self) -> Result<Vec<Vec<u8>>, Self::Fail>;
    fn behind(&self, lacks: &[String]) -> Self::Fail;
    fn unread(&self, f: Self::Fail) -> Self::Fail;
    fn unread_on(&self, chains: &[u64], f: Self::Fail) -> Self::Fail {
        let _ = chains;
        self.unread(f)
    }
    fn placed(&self) -> Vec<Placed> {
        Vec::new()
    }
    fn out(&self) -> Vec<Own> {
        Vec::new()
    }
}

impl<E: End + Facts> Held for E {
    type Fail = E::Fail;
    fn pile(&self) -> Result<Vec<Vec<u8>>, E::Fail> {
        End::pile(self)
    }
    fn behind(&self, lacks: &[String]) -> E::Fail {
        End::behind(self, lacks)
    }
    fn unread(&self, f: E::Fail) -> E::Fail {
        End::unread(self, f)
    }
    fn unread_on(&self, chains: &[u64], f: E::Fail) -> E::Fail {
        End::unread_on(self, chains, f)
    }
    fn placed(&self) -> Vec<Placed> {
        End::read_queue(self).map(|q| placed_in(&q)).unwrap_or_default()
    }
    fn out(&self) -> Vec<Own> {
        End::read_queue(self).map(|q| out_in(&q)).unwrap_or_default()
    }
}

pub fn out_in(q: &zikaron_seal::queue::Queue) -> Vec<Own> {
    let mut out: Vec<Own> = Vec::new();
    for step in q.items.iter().map(|i| &i.step) {
        let (Some((txs, chain)), Some(nonce)) = (step.awaited(), step.nonce()) else { continue };
        for tx in txs {
            let Some(hash) = zikaron::hexfmt::decode(&tx).and_then(|b| <[u8; 32]>::try_from(b).ok()) else { continue };
            if !out.iter().any(|o| o.tx == hash) {
                out.push(q.raw_of(&tx).and_then(Own::of_raw).unwrap_or(Own { chain: Some(chain), from: None, nonce, tx: hash }));
            }
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Placed {
    pub id: String,
    pub chain: u64,
    pub sent: bool,
}

pub fn placed_in(q: &zikaron_seal::queue::Queue) -> Vec<Placed> {
    let mut out: Vec<Placed> = q.items.iter().map(|i| Placed { id: bare(&i.id), chain: i.step.awaited().map_or(i.chain, |(_, c)| c), sent: i.step.in_flight() }).collect();
    out.extend(q.anchored.iter().map(|(id, c)| Placed { id: bare(id), chain: *c, sent: true }));
    out.extend(q.blocks.iter().map(|b| Placed { id: bare(&b.id), chain: b.chain, sent: true }));
    out.sort();
    out.dedup();
    out
}

#[derive(Clone, Debug)]
pub struct Ask {
    pub root: PathBuf,
    pub lanes: Vec<Lane>,
    pub own: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Lane {
    pub chain: u64,
    pub registry: [u8; 20],
    pub from_block: u64,
    pub eps: Vec<Endpoint>,
    pub sites: zikaron_anchor::revoke::Sites,
}

impl Ask {
    pub fn anchoring(&self) -> &Lane {
        &self.lanes[0]
    }

    pub fn from_block_of(&self, chain: u64) -> Option<u64> {
        self.lanes.iter().find(|l| l.chain == chain).map(|l| l.from_block)
    }
}

pub fn ask(root: PathBuf, ground: &zikaron_seal::ground::Ground, eps: &[Endpoint], own: Option<String>) -> Result<Ask, Trouble> {
    let chain = ground.chain_id().ok_or_else(|| Trouble::text(Code::NoChainId, ""))?;
    let registry = ground.registry().ok_or_else(|| Trouble::text(Code::NoRegistry, ""))?;
    let of = |c: u64| -> Vec<Endpoint> { eps.iter().filter(|e| e.chain == c).cloned().collect() };
    let first = Lane { chain, registry, from_block: ground.from_block(), eps: of(chain), sites: crate::sites::of(ground, chain) };
    if first.eps.is_empty() {
        return Err(Trouble::text(Code::NoEndpoint, chain.to_string()));
    }
    let mut lanes = vec![first];
    for c in ground.other_chains() {
        if let Some((registry, from_block)) = ground.window_of(c) {
            lanes.push(Lane { chain: c, registry, from_block, eps: of(c), sites: crate::sites::of(ground, c) });
        }
    }
    Ok(Ask { root, lanes, own })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub senders: Vec<String>,
    pub anchored: Vec<String>,
    pub on_chain: Vec<(u64, String)>,
    pub earliest: Vec<(String, (u64, String))>,
    pub verified: Vec<String>,
    pub missing: Vec<String>,
    pub unread: Vec<Why>,
    pub unread_codes: Vec<Code>,
    pub on_unread: Vec<String>,
}

fn bare(s: &str) -> String {
    s.trim().trim_start_matches("0x").to_ascii_lowercase()
}

pub fn read<H: Held>(ask: &Ask, end: &H) -> Result<Reading, H::Fail> {
    let pile = end.pile()?;
    let mut verified: Vec<String> = pile.iter().filter_map(|b| zikaron_glue::book::check(b).ok()).map(|e| bare(&e.id_hex())).collect();
    verified.sort();
    verified.dedup();
    let moved_to = moved_to(ask, &pile);
    let senders = lineage(&pile, ask.own.as_deref(), moved_to.as_deref());
    let (mut anchors, mut chains, mut unread) = (Vec::new(), Vec::new(), Vec::new());
    let mut unread_chains: Vec<u64> = Vec::new();
    let mut unread_codes: Vec<Code> = Vec::new();
    let collected = std::sync::Arc::new(crate::Collected::of(end));
    let each: Vec<zikaron_anchor::endpoints::Each<Lane>> = ask.lanes.iter().map(|l| zikaron_anchor::endpoints::Each::new(l.chain, l.clone(), None)).collect();
    let (facts, given) = (collected.clone(), senders.clone());
    let got = zikaron_anchor::endpoints::each_chain(each, move |_, lane: Lane| read_lane(&lane, &given, &*facts), |_, _| {});
    collected.replay(end);
    for (i, (chain, got)) in got.into_iter().enumerate() {
        let got = match got {
            zikaron_anchor::endpoints::Got::Read(f) => Ok(f),
            zikaron_anchor::endpoints::Got::Failed(t) => Err(t),
            zikaron_anchor::endpoints::Got::Late | zikaron_anchor::endpoints::Got::Lost => Err(Trouble::text(Code::Unreachable, chain.to_string())),
        };
        match got {
            Ok(fragment) => {
                for (into, member) in [(&mut anchors, fragment.member("anchors")), (&mut chains, fragment.member("basis").and_then(|b| b.member("chains")))] {
                    if let Some(zikaron::json::Value::Arr(xs)) = member {
                        into.extend(xs.iter().cloned());
                    }
                }
            }
            Err(t) if t.code == Code::AuditInput => return Err(t.into()),
            Err(t) if i == 0 => return Err(end.unread_on(&[chain], t.into())),
            Err(t) => {
                unread_chains.push(chain);
                unread_codes.push(t.code);
                unread.push(Why::AtChain { chain, why: Box::new(Why::Each(vec![Why::Text(t.code.as_str().to_string()), t.why])) });
            }
        }
    }
    let fragment = zikaron::json::Value::Obj(vec![
        ("anchors".to_string(), zikaron::json::Value::Arr(anchors)),
        ("basis".to_string(), zikaron_anchor::scan::basis_of_chains(chains)),
    ]);
    let mut on_chain: Vec<(u64, String)> = match fragment.member("anchors") {
        Some(zikaron::json::Value::Arr(a)) => a
            .iter()
            .filter_map(|x| match (x.member("chainId"), x.member("hash").and_then(zikaron::json::Value::as_str)) {
                (Some(zikaron::json::Value::Int(c)), Some(h)) => Some((*c, bare(h))),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    on_chain.sort();
    on_chain.dedup();
    let mut anchored: Vec<String> = on_chain.iter().map(|(_, h)| h.clone()).collect();
    anchored.sort();
    anchored.dedup();
    let mut owners: Vec<&str> = ask.own.as_deref().into_iter().collect();
    owners.extend(moved_to.as_deref());
    let book = zikaron_glue::book::read(&pile, &fragment).ok();
    let missing = missing_in(book.as_ref(), &pile, &owners, &anchored, &verified);
    let earliest = book.map(|b| zikaron_glue::book::earliest_anchors(&b.rows("anchored"))).unwrap_or_default();
    let unanchored: Vec<String> = verified.iter().filter(|h| anchored.binary_search(h).is_err()).cloned().collect();
    let on_unread = on_unread_of(&unanchored, &unread_chains, &end.placed());
    Ok(Reading { senders, anchored, on_chain, earliest, verified, missing, unread, unread_codes, on_unread })
}

pub fn on_unread_of(unanchored: &[String], unread: &[u64], placed: &[Placed]) -> Vec<String> {
    if unread.is_empty() {
        return Vec::new();
    }
    unanchored
        .iter()
        .filter(|id| {
            let at: Vec<&Placed> = placed.iter().filter(|p| p.id == bare(id)).collect();
            at.is_empty() || at.iter().any(|p| p.sent && (p.chain == 0 || unread.contains(&p.chain)))
        })
        .cloned()
        .collect()
}

pub fn lineage(pile: &[Vec<u8>], own: Option<&str>, moved_to: Option<&str>) -> Vec<String> {
    let mut senders: Vec<String> = pile.iter().filter_map(|b| zikaron_glue::book::check(b).ok()).map(|e| e.author).collect();
    senders.extend(own.map(str::to_string));
    senders.extend(moved_to.map(str::to_string));
    let mut senders: Vec<String> = senders.iter().map(|s| format!("0x{}", bare(s))).collect();
    senders.sort();
    senders.dedup();
    senders
}

pub fn lineage_bytes(lineage: &[String]) -> Vec<[u8; 20]> {
    lineage.iter().filter_map(|s| zikaron::hexfmt::decode(s).and_then(|b| b.try_into().ok())).collect()
}

fn book_office(own: Option<&str>, lanes: &[Lane]) -> Option<String> {
    let own: [u8; 20] = zikaron::hexfmt::decode(&format!("0x{}", bare(own?)))?.try_into().ok()?;
    let each: Vec<zikaron_anchor::endpoints::Each<Lane>> = lanes.iter().map(|l| zikaron_anchor::endpoints::Each::new(l.chain, l.clone(), Some(zikaron_anchor::patience::within(3)))).collect();
    let read = zikaron_anchor::endpoints::each_chain(
        each,
        move |_, l: Lane| -> Result<Option<String>, ()> {
            crate::book::ahead(&l.eps, l.chain, l.sites.book, &[(zikaron_anchor::book::Call::Current, own)], &|_| Vec::new());
            let Ok(crate::book::State::At(at)) = crate::book::state(&l.eps, l.chain, l.sites.book) else { return Ok(None) };
            let Ok(k) = crate::book::address(&l.eps, l.chain, &at, zikaron_anchor::book::Call::Current, &own) else { return Ok(None) };
            Ok((k != own).then(|| zikaron::hexfmt::encode(&k)))
        },
        |_, _| {},
    );
    read.into_iter().find_map(|(_, got)| match got {
        zikaron_anchor::endpoints::Got::Read(k) => k,
        _ => None,
    })
}

pub fn moved_to(ask: &Ask, pile: &[Vec<u8>]) -> Option<String> {
    book_office(ask.own.as_deref(), &ask.lanes).filter(|k| zikaron_glue::book::behind_book(pile, Some(k)))
}

fn read_lane(lane: &Lane, senders: &[String], facts: &dyn Facts) -> Result<zikaron::json::Value, Trouble> {
    if lane.eps.is_empty() {
        return Err(Trouble::text(Code::NoEndpoint, lane.chain.to_string()));
    }
    let (eps, left) = crate::batch::serving_eps(&lane.eps, lane.chain)?;
    let (head, _) = crate::node::head_block(&eps, lane.chain).map_err(|t| crate::batch::with_left(t, &left))?;
    let registries: Vec<String> = lane.sites.registries(&[lane.registry]).iter().map(|r| zikaron::hexfmt::encode(r)).collect();
    let window = zikaron_glue::basis::Window { chain: lane.chain, registries: &registries, from_block: lane.from_block, to_block: head.max(lane.from_block), senders };
    let basis = zikaron::json::canon_bytes(&zikaron_glue::basis::basis_of(&window));
    match crate::agree::scan(&eps, &basis, facts).map_err(|t| crate::batch::with_left(t, &left))? {
        crate::agree::Scan::Basis(a) => Ok(a.fragment),
        crate::agree::Scan::NoLabel { .. } => Err(Trouble::text(Code::AuditInput, "")),
    }
}

pub fn missing_of(pile: &[Vec<u8>], fragment: &zikaron::json::Value, owners: &[&str], anchored: &[String], verified: &[String]) -> Vec<String> {
    missing_in(zikaron_glue::book::read(pile, fragment).ok().as_ref(), pile, owners, anchored, verified)
}

fn missing_in(read: Option<&zikaron_glue::book::Ledger>, pile: &[Vec<u8>], owners: &[&str], anchored: &[String], verified: &[String]) -> Vec<String> {
    let Some(read) = read else {
        return anchored.iter().filter(|h| verified.binary_search(h).is_err()).cloned().collect();
    };
    let hash = |r: &zikaron::json::Value, k: &str| r.member(k).and_then(zikaron::json::Value::as_str).map(bare);
    let in_pile: std::collections::BTreeSet<String> = pile.iter().map(|b| zikaron::hexfmt::encode(&zikaron_glue::book::entry_id(b))).map(|h| bare(&h)).collect();
    let mut out: Vec<String> = read.rows("missing").iter().filter_map(|r| hash(r, "hash").or_else(|| r.as_str().map(bare))).chain(read.rows("unproven").iter().filter_map(|r| hash(r, "hash"))).filter(|h| !in_pile.contains(h)).collect();
    for own in owners.iter().map(|o| bare(o)).filter(|o| !read.lineage.iter().any(|k| bare(k) == *o)) {
        out.extend(read.rows("discarded").iter().filter(|r| hash(r, "sender").as_deref() == Some(own.as_str())).filter_map(|r| hash(r, "hash")));
    }
    out.sort();
    out.dedup();
    out
}

pub fn tail<H: Held>(ask: &Ask, end: &H) -> Result<(Vec<String>, usize), H::Fail> {
    let r = read(ask, end)?;
    Ok((r.missing, r.anchored.len()))
}

#[derive(Clone, Debug)]
pub struct Pass {
    reading: Reading,
    root: PathBuf,
    out: Vec<Own>,
}

impl Pass {
    pub fn reading(&self) -> &Reading {
        &self.reading
    }

    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    pub fn out(&self) -> &[Own] {
        &self.out
    }

    pub fn anchors(&self) -> Vec<zikaron_glue::pack::Anchor> {
        self.reading.earliest.iter().map(|(entry_id, (chain_id, tx))| zikaron_glue::pack::Anchor { entry_id: entry_id.clone(), chain_id: *chain_id, tx: tx.clone() }).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Touches {
    All,
    Only(Vec<String>),
    None,
}

impl Touches {
    pub fn held<'a>(&self, on_unread: &'a [String]) -> Vec<&'a String> {
        match self {
            Touches::All => on_unread.iter().collect(),
            Touches::Only(ids) => on_unread.iter().filter(|h| ids.iter().any(|i| bare(i) == bare(h))).collect(),
            Touches::None => Vec::new(),
        }
    }
}

pub fn pass<H: Held>(ask: &Ask, end: &H, touches: &Touches) -> Result<Pass, H::Fail> {
    let r = read(ask, end).map_err(|f| end.unread(f))?;
    if !r.missing.is_empty() {
        return Err(end.behind(&r.missing));
    }
    if !touches.held(&r.on_unread).is_empty() {
        let chains: Vec<u64> = r.unread.iter().filter_map(|w| match w {
            Why::AtChain { chain, .. } => Some(*chain),
            _ => None,
        }).collect();
        let code = r.unread_codes.first().copied().unwrap_or(Code::Unreachable);
        return Err(end.unread_on(&chains, Trouble::new(code, Why::Each(r.unread.clone())).into()));
    }
    Ok(Pass { reading: r, root: ask.root.clone(), out: end.out() })
}

