use crate::auditx::{Ground, Scan};
use crate::chainx::Endpoint;
use crate::fault::{Fault, Known};
use crate::key::Address;
use crate::lang::Key;
use crate::readnets::Net;
use zikaron::json::Value;
use zikaron_anchor::scan::Emitters;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    Agreed(usize),
    Single,
    Down,
    Fingerprint,
}

impl Reading {
    pub fn admits(self) -> bool {
        matches!(self, Reading::Agreed(_) | Reading::Single)
    }

    pub fn code(self) -> &'static str {
        match self {
            Reading::Agreed(_) => "agreed",
            Reading::Single => "single",
            Reading::Down => "down",
            Reading::Fingerprint => "fingerprint",
        }
    }

    pub fn key(self) -> Key {
        match self {
            Reading::Agreed(_) => Key::BadgeAgreed,
            Reading::Single => Key::BadgeSingle,
            Reading::Down => Key::BadgeDown,
            Reading::Fingerprint => Key::BadgeFingerprint,
        }
    }
}

pub fn gate(net: &Net) -> Reading {
    gate_said(net).0
}

pub fn gate_said(net: &Net) -> (Reading, Option<Fault>) {
    gate_said_against(net, crate::pinned::CODE_HASH)
}

pub fn gate_said_against(net: &Net, pinned: &str) -> (Reading, Option<Fault>) {
    let (reading, said, _) = gate_counted_against(net, pinned);
    (reading, said)
}

fn gate_counted_against(net: &Net, pinned: &str) -> (Reading, Option<Fault>, Net) {
    use crate::chainx::{FingerprintGate as Gate, FingerprintMiss as Why};
    let (gate, counted) = crate::chainx::fingerprint_gate_counted(net.chain_id, &net.registry.0, &net.nodes, pinned);
    let on_counted = Net { nodes: net.nodes.iter().filter(|u| counted.contains(u)).cloned().collect(), ..net.clone() };
    let (reading, said) = match gate {
        Gate::Agreed(n) => (Reading::Agreed(n), None),
        Gate::Single => (Reading::Single, None),
        Gate::Fingerprint => (Reading::Fingerprint, None),
        Gate::Down(misses) => {
            let mut first: Option<Fault> = None;
            for m in &misses {
                if let Why::Trouble(t) = &m.why {
                    first.get_or_insert(crate::chainx::said_fault(m.url.as_str(), t));
                }
            }
            let words = crate::lang::both_of(|| {
                let mut words: Vec<String> = Vec::new();
                for m in &misses {
                    let url = m.url.as_str();
                    match &m.why {
                        Why::NotAddress => words.push(format!("{}: not a node address", zikaron_net::sayable(url))),
                        Why::Trouble(t) => words.push(crate::chainx::trouble_said(url, t)),
                        Why::OtherChain(said) => words.push(format!("{}: eth_chainId {said}", zikaron_net::sayable(url))),
                        Why::NoCode => words.push(format!("{}: eth_getCode answered no code", zikaron_net::sayable(url))),
                    }
                }
                words.join(" · ")
            });
            let f = match first.filter(|f| f.which().is_some()) {
                Some(f) => f.retold(words),
                None => Fault::known(Known::Unreachable, words),
            };
            (Reading::Down, Some(f))
        }
    };
    (reading, said, on_counted)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Missed {
    pub chain_id: u64,
    pub registry: Address,
    pub from_block: u64,
    pub name: String,
    pub reading: Reading,
    pub nodes: usize,
}

impl Missed {
    pub fn key(&self) -> Key {
        match (self.reading, self.nodes) {
            (Reading::Down, 0) => Key::BadgeNoNode,
            (r, _) => r.key(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Wide {
    pub fragment: Value,
    pub anchors: usize,
    pub asked: usize,
    pub single_source: bool,
    pub unanswered: Vec<String>,
    pub emitters: Emitters,
    pub missed: Vec<Missed>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    First,
    Agreed,
}

#[derive(Clone)]
struct Window {
    chain_id: u64,
    from_block: u64,
    registries: Vec<Address>,
    eps: Vec<Endpoint>,
    from: Vec<(Address, String, u64)>,
    sites: zikaron_anchor::revoke::Sites,
    gate: Option<Net>,
}

fn basis_of(w: &Window, to_block: u64, senders: &[String]) -> Value {
    let window = Value::Obj(vec![
        ("chainId".to_string(), Value::Int(w.chain_id)),
        ("fromBlock".to_string(), Value::Int(w.from_block)),
        ("registries".to_string(), Value::Arr(w.registries.iter().map(|r| Value::Str(r.hex())).collect())),
        ("senders".to_string(), Value::Arr(senders.iter().map(|s| Value::Str(s.clone())).collect())),
        ("toBlock".to_string(), Value::Int(to_block)),
    ]);
    Value::Obj(vec![("chains".to_string(), Value::Arr(vec![window]))])
}

fn arr<'a>(v: &'a Value, k: &str) -> Vec<Value> {
    match v.member(k) {
        Some(Value::Arr(a)) => a.clone(),
        _ => Vec::new(),
    }
}

fn windows(main: Option<(&[Endpoint], &Ground)>, nets: &[Net]) -> Vec<Window> {
    let mut out: Vec<Window> = Vec::new();
    let mut add = |chain_id: u64, registry: Address, from_block: u64, eps: Vec<Endpoint>, name: String, sites: zikaron_anchor::revoke::Sites| {
        match out.iter_mut().find(|w| w.chain_id == chain_id) {
            Some(w) => {
                w.from_block = w.from_block.min(from_block);
                if !w.registries.contains(&registry) {
                    w.registries.push(registry);
                }
                for e in eps {
                    if !w.eps.iter().any(|x| x.url == e.url) {
                        w.eps.push(e);
                    }
                }
                match w.from.iter_mut().find(|(r, _, _)| *r == registry) {
                    Some(one) => one.2 = one.2.min(from_block),
                    None => w.from.push((registry, name, from_block)),
                }
            }
            None => out.push(Window { chain_id, from_block, registries: vec![registry], eps, from: vec![(registry, name, from_block)], sites, gate: None }),
        }
    };
    if let Some((eps, g)) = main {
        let mine: Vec<Endpoint> = eps.iter().filter(|e| e.chain == g.chain).cloned().collect();
        add(g.chain, g.registry, g.from_block, mine, crate::readnets::chain_name(g.chain, None), g.sites);
        for w in &g.earlier {
            let theirs: Vec<Endpoint> = eps.iter().filter(|e| e.chain == w.chain).cloned().collect();
            add(w.chain, w.registry, w.from_block, theirs, crate::readnets::chain_name(w.chain, None), w.sites);
        }
    }
    for n in nets {
        if out.iter().any(|w| w.chain_id == n.chain_id) {
            continue;
        }
        out.push(Window { chain_id: n.chain_id, from_block: n.from_block, registries: vec![n.registry], eps: Vec::new(), from: vec![(n.registry, n.name(), n.from_block)], sites: n.sites, gate: Some(n.clone()) });
    }
    for w in out.iter_mut() {
        let read: Vec<[u8; 20]> = w.registries.iter().map(|r| r.0).collect();
        w.registries = w.sites.registries(&read).into_iter().map(Address).collect();
    }
    out.sort_by_key(|w| w.chain_id);
    out
}

pub fn scan(main: Option<(&[Endpoint], &Ground)>, nets: &[Net], senders: &[String], ask: Ask) -> Result<Wide, Fault> {
    scan_picked(main, nets, senders, ask, &zikaron_anchor::scan::Pick::All)
}

pub fn scan_picked(main: Option<(&[Endpoint], &Ground)>, nets: &[Net], senders: &[String], ask: Ask, pick: &zikaron_anchor::scan::Pick) -> Result<Wide, Fault> {
    scan_landing(main, nets, senders, ask, pick, &mut |_| {})
}

pub struct Part<'a> {
    pub wide: &'a Wide,
    pub reading: &'a [u64],
    pub all: usize,
    pub unread: &'a [Missed],
}

impl Part<'_> {
    pub fn done(&self) -> usize {
        self.all - self.reading.len()
    }

    pub fn all(&self) -> usize {
        self.all
    }
}

#[derive(Clone)]
struct Read {
    fragment: Value,
    emitters: Option<Emitters>,
    asked: usize,
    single: bool,
    said: Vec<String>,
}

#[derive(Clone)]
struct Miss {
    fault: Option<Fault>,
    reading: Reading,
    said: Vec<String>,
}

fn read_window(w: Window, senders: &[String], ask: Ask, pick: &zikaron_anchor::scan::Pick) -> Result<Read, Miss> {
    let mut w = w;
    if let Some(n) = w.gate.take() {
        let (reading, _, n) = gate_counted_against(&n, crate::pinned::CODE_HASH);
        if !reading.admits() {
            return Err(Miss { fault: None, reading, said: Vec::new() });
        }
        w.eps = n.endpoints();
    }
    let down = |f: Fault| Miss { fault: Some(f), reading: Reading::Down, said: Vec::new() };
    let (head, _) = crate::chainx::head_block(&w.eps, w.chain_id).map_err(down)?;
    let bytes = zikaron::json::canon_bytes(&basis_of(&w, head.max(w.from_block), senders));
    match ask {
        Ask::First => {
            let (s, e, said) = crate::auditx::scan_table_picked(&w.eps, &bytes, pick).map_err(|u| Miss { said: u.unanswered, ..down(u.fault) })?;
            Ok(Read { fragment: s.fragment, emitters: Some(e), asked: s.asked, single: true, said })
        }
        Ask::Agreed => match crate::auditx::scan_agreed_bytes_picked(&w.eps, &bytes, crate::auditx::Facts::Bare, pick).map_err(down)? {
            Scan::Basis(a) => Ok(Read { fragment: a.fragment, emitters: None, asked: a.asked, single: a.single_source, said: a.unanswered }),
            Scan::NoLabel { .. } => Err(down(Fault::known(Known::AuditInput, crate::lang::both_of(|| crate::lang::t(Key::Tail083).to_string())))),
        },
    }
}

#[derive(Default)]
struct Gathered {
    read: Vec<(u64, Read)>,
    missed: Vec<Missed>,
    unanswered: Vec<String>,
    first: Option<Fault>,
}

impl Gathered {
    fn take(&mut self, w: &Window, got: zikaron_anchor::endpoints::Got<Read, Miss>) {
        use zikaron_anchor::endpoints::Got;
        let (fault, reading, said) = match got {
            Got::Read(r) => {
                self.read.push((w.chain_id, r));
                self.read.sort_by_key(|(c, _)| *c);
                return;
            }
            Got::Failed(m) => (m.fault, m.reading, m.said),
            Got::Late | Got::Lost => (Some(crate::chainx::late(w.chain_id)), Reading::Down, Vec::new()),
        };
        if let Some(f) = fault {
            if said.is_empty() {
                self.unanswered.push(f.evidence());
            }
            self.first.get_or_insert(f);
        }
        self.unanswered.extend(said);
        let nodes = w.gate.as_ref().map_or(w.eps.len(), |n| n.nodes.len());
        for (registry, name, from_block) in &w.from {
            self.missed.push(Missed { chain_id: w.chain_id, registry: *registry, from_block: *from_block, name: name.clone(), reading, nodes });
        }
        self.missed.sort_by_key(|m| m.chain_id);
    }

    fn wide(&self) -> Wide {
        let mut chains: Vec<Value> = Vec::new();
        let mut emitters = Emitters::new();
        let (mut asked, mut single_source) = (0usize, false);
        let mut unanswered = self.unanswered.clone();
        let mut fragments: Vec<Value> = Vec::new();
        for (_, r) in &self.read {
            if let Some(b) = r.fragment.member("basis") {
                chains.extend(arr(b, "chains"));
            }
            fragments.push(r.fragment.clone());
            emitters.extend(r.emitters.clone().unwrap_or_default());
            asked += r.asked;
            single_source |= r.single;
            unanswered.extend(r.said.iter().cloned());
        }
        let fragment = zikaron_anchor::scan::joined(&fragments, zikaron_anchor::scan::basis_of_chains(chains));
        let count = arr(&fragment, "anchors").len() + zikaron_anchor::scan::candidates_in(&fragment).len();
        Wide { fragment, anchors: count, asked, single_source, unanswered, emitters, missed: self.missed.clone() }
    }
}

pub fn scan_landing(main: Option<(&[Endpoint], &Ground)>, nets: &[Net], senders: &[String], ask: Ask, pick: &zikaron_anchor::scan::Pick, part: &mut dyn FnMut(Part<'_>)) -> Result<Wide, Fault> {
    scan_landing_said(main, nets, senders, ask, pick, part).map_err(Fault::from)
}

pub fn scan_landing_said(main: Option<(&[Endpoint], &Ground)>, nets: &[Net], senders: &[String], ask: Ask, pick: &zikaron_anchor::scan::Pick, part: &mut dyn FnMut(Part<'_>)) -> Result<Wide, crate::auditx::Unread> {
    let ws = windows(main, nets);
    let each: Vec<zikaron_anchor::endpoints::Each<Window>> = ws.iter().map(|w| zikaron_anchor::endpoints::Each::new(w.chain_id, w.clone(), None)).collect();
    let (senders_in, pick_in) = (senders.to_vec(), pick.clone());
    let mut gathered = Gathered::default();
    let mut reading: Vec<u64> = ws.iter().map(|w| w.chain_id).collect();
    let all = ws.len();
    zikaron_anchor::endpoints::each_chain(
        each,
        move |_, w| read_window(w, &senders_in, ask, &pick_in),
        |chain, got| {
            let Some(w) = ws.iter().find(|w| w.chain_id == chain) else { return };
            reading.retain(|c| *c != chain);
            gathered.take(w, got.clone());
            if !reading.is_empty() && reading.len() < all {
                let mut unread = gathered.missed.clone();
                for w in ws.iter().filter(|w| reading.contains(&w.chain_id)) {
                    unread.extend(w.from.iter().map(|(registry, name, from_block)| Missed { chain_id: w.chain_id, registry: *registry, from_block: *from_block, name: name.clone(), reading: Reading::Down, nodes: w.eps.len() }));
                }
                part(Part { wide: &gathered.wide(), reading: &reading, all, unread: &unread });
            }
        },
    );
    if gathered.read.is_empty() {
        let names = named(&gathered.missed);
        let fault = match gathered.first.take() {
            Some(f) => Fault::known(f.which().unwrap_or(Known::ScanRefused), format!("{} · {}", f.tail(), names)),
            None => Fault::known(Known::ScanRefused, names),
        };
        return Err(crate::auditx::Unread { fault, unanswered: gathered.unanswered });
    }
    Ok(gathered.wide())
}

pub fn with_unread_windows(fragment: &Value, missed: &[Missed], senders: &[String]) -> Value {
    if missed.is_empty() {
        return fragment.clone();
    }
    let basis = fragment.member("basis").cloned().unwrap_or(Value::Null);
    let mut chains = arr(&basis, "chains");
    let read_to = |chains: &[Value], chain: u64| -> Option<u64> {
        chains
            .iter()
            .filter(|w| w.member("chainId") == Some(&Value::Int(chain)) && matches!(w.member("registries"), Some(Value::Arr(r)) if !r.is_empty()))
            .filter_map(|w| match w.member("toBlock") {
                Some(Value::Int(n)) => Some(*n),
                _ => None,
            })
            .max()
    };
    let mut unread: Vec<(u64, u64)> = Vec::new();
    for m in missed {
        match unread.iter_mut().find(|(c, _)| *c == m.chain_id) {
            Some((_, from)) => *from = (*from).min(m.from_block),
            None => unread.push((m.chain_id, m.from_block)),
        }
    }
    for (chain, from) in unread {
        let at = read_to(&chains, chain).map(|to| to.saturating_add(1)).unwrap_or(from);
        chains.push(Value::Obj(vec![
            ("chainId".to_string(), Value::Int(chain)),
            ("fromBlock".to_string(), Value::Int(at)),
            ("registries".to_string(), Value::Arr(Vec::new())),
            ("senders".to_string(), Value::Arr(senders.iter().map(|s| Value::Str(s.clone())).collect())),
            ("toBlock".to_string(), Value::Int(at)),
        ]));
    }
    let key = |w: &Value| {
        let int = |k: &str| match w.member(k) {
            Some(Value::Int(n)) => *n,
            _ => 0,
        };
        (int("chainId"), int("fromBlock"))
    };
    chains.sort_by_key(key);
    let mut out: Vec<(String, Value)> = Vec::new();
    if let Value::Obj(m) = fragment {
        for (k, v) in m {
            if k == "basis" {
                let mut b: Vec<(String, Value)> = match &basis {
                    Value::Obj(x) => x.clone(),
                    _ => Vec::new(),
                };
                for (bk, bv) in b.iter_mut() {
                    if bk == "chains" {
                        *bv = Value::Arr(chains.clone());
                    }
                }
                out.push((k.clone(), Value::Obj(b)));
            } else {
                out.push((k.clone(), v.clone()));
            }
        }
    }
    Value::Obj(out)
}

pub fn named(missed: &[Missed]) -> String {
    missed.iter().map(|m| format!("{} {}", m.name, crate::lang::t(m.key()))).collect::<Vec<_>>().join(" · ")
}

pub fn listed(at: Option<&crate::kitsindex::AnchoredOn>, held: &[zikaron_seal::ground::Chain]) -> bool {
    let Some(a) = at else { return true };
    let Some(reg) = Address::parse(&a.registry) else { return false };
    zikaron_seal::ground::holds(held, a.chain_id, &reg.0)
}

pub fn basis_key(ground: Option<&Ground>, nets: &[Net]) -> Vec<u8> {
    let window = |chain: u64, registry: String, from: u64| Value::Obj(vec![("chainId".to_string(), Value::Int(chain)), ("fromBlock".to_string(), Value::Int(from)), ("registry".to_string(), Value::Str(registry))]);
    let mut chains: Vec<Value> = ground.map(|g| window(g.chain, g.registry.hex(), g.from_block)).into_iter().collect();
    chains.extend(ground.iter().flat_map(|g| g.earlier.iter().map(|w| window(w.chain, w.registry.hex(), w.from_block))));
    chains.extend(nets.iter().map(|n| window(n.chain_id, n.registry.hex(), n.from_block)));
    zikaron::json::canon_bytes(&Value::Arr(chains))
}

pub fn carrier(main: Option<&Ground>, nets: &[Net]) -> Ground {
    match (main, nets.first()) {
        (Some(g), _) => g.clone(),
        (None, Some(n)) => Ground { chain: n.chain_id, registry: n.registry, from_block: n.from_block, to_block: n.from_block, senders: Vec::new(), earlier: Vec::new(), sites: n.sites },
        (None, None) => Ground { chain: 0, registry: Address([0u8; 20]), from_block: 0, to_block: 0, senders: Vec::new(), earlier: Vec::new(), sites: zikaron_anchor::revoke::Sites::default() },
    }
}
