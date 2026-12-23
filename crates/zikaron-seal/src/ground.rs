use zikaron::json::Value;

pub const SETTINGS_FILE: &str = "desk.json";

pub const CHAINS: &str = "chains";
pub const CHAIN_ID: &str = "chainId";
pub const REGISTRY: &str = "registry";
pub const FROM_BLOCK: &str = "fromBlock";
pub const ENDPOINTS: &str = "endpoints";
pub const EARLIER: &str = "earlier";
pub const PUBLISH: &str = "publish";
pub const REST: &str = "restApis";
pub const REST_ON: &str = "restApiMode";
pub const LOG_INDEXES: &str = "logIndexes";
pub const LOG_INDEXES_SEEDED: &str = "logIndexesSeeded";
pub const NODES_SEEDED: &str = "nodesSeeded";
pub const LOG_ASKS: &str = "logAsks";
pub const NAME: &str = "name";
pub const NODES: &str = "nodes";
pub const REVOCATIONS: &str = "revocations";
pub const BOOK: &str = "book";
pub const STANDING: &str = "standing";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Standing {
    Write,
    Earlier,
    Watch,
}

impl Standing {
    pub const ALL: [Standing; 3] = [Standing::Write, Standing::Earlier, Standing::Watch];

    pub fn word(self) -> &'static str {
        match self {
            Standing::Write => "write",
            Standing::Earlier => "earlier",
            Standing::Watch => "watch",
        }
    }

    pub fn of(word: &str) -> Option<Standing> {
        Standing::ALL.into_iter().find(|s| s.word() == word)
    }

    pub fn anchors(self) -> bool {
        matches!(self, Standing::Write | Standing::Earlier)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    pub chain_id: u64,
    pub standing: Standing,
    pub name: Option<String>,
    pub registry: [u8; 20],
    pub from_block: u64,
    pub revocations: Option<[u8; 20]>,
    pub book: Option<[u8; 20]>,
    pub nodes: Vec<String>,
    pub rest: Vec<String>,
    pub log_indexes: Vec<String>,
    pub log_indexes_seeded: Vec<String>,
    pub nodes_seeded: Vec<String>,
}

impl Chain {
    pub fn new(chain_id: u64, standing: Standing, registry: [u8; 20], from_block: u64) -> Chain {
        Chain { chain_id, standing, name: None, registry, from_block, revocations: None, book: None, nodes: Vec::new(), rest: Vec::new(), log_indexes: Vec::new(), log_indexes_seeded: Vec::new(), nodes_seeded: Vec::new() }
    }

    pub fn specs(&self) -> Vec<String> {
        self.nodes.iter().map(|u| spec_of(self.chain_id, u)).collect()
    }

    pub fn value(&self) -> Value {
        let mut m = vec![
            (CHAIN_ID.to_string(), Value::Int(self.chain_id)),
            (FROM_BLOCK.to_string(), Value::Int(self.from_block)),
            (REGISTRY.to_string(), Value::Str(zikaron::hexfmt::encode(&self.registry))),
            (STANDING.to_string(), Value::Str(self.standing.word().to_string())),
        ];
        if let Some(n) = &self.name {
            m.push((NAME.to_string(), Value::Str(n.clone())));
        }
        if let Some(a) = self.revocations {
            m.push((REVOCATIONS.to_string(), Value::Str(zikaron::hexfmt::encode(&a))));
        }
        if let Some(a) = self.book {
            m.push((BOOK.to_string(), Value::Str(zikaron::hexfmt::encode(&a))));
        }
        if !self.nodes.is_empty() {
            m.push((NODES.to_string(), Value::Arr(self.nodes.iter().map(|x| Value::Str(x.clone())).collect())));
        }
        if !self.rest.is_empty() {
            m.push((REST.to_string(), Value::Arr(self.rest.iter().map(|x| Value::Str(x.clone())).collect())));
        }
        if !self.log_indexes.is_empty() {
            m.push((LOG_INDEXES.to_string(), Value::Arr(self.log_indexes.iter().map(|x| Value::Str(x.clone())).collect())));
        }
        if !self.log_indexes_seeded.is_empty() {
            m.push((LOG_INDEXES_SEEDED.to_string(), Value::Arr(self.log_indexes_seeded.iter().map(|x| Value::Str(x.clone())).collect())));
        }
        if !self.nodes_seeded.is_empty() {
            m.push((NODES_SEEDED.to_string(), Value::Arr(self.nodes_seeded.iter().map(|x| Value::Str(x.clone())).collect())));
        }
        Value::Obj(m)
    }

    fn of_value(x: &Value) -> Option<Chain> {
        let chain_id = match x.member(CHAIN_ID) {
            Some(Value::Int(n)) => *n,
            _ => return None,
        };
        let from_block = match x.member(FROM_BLOCK) {
            Some(Value::Int(n)) => *n,
            _ => return None,
        };
        let standing = match x.member(STANDING) {
            Some(Value::Str(w)) => Standing::of(w)?,
            _ => return None,
        };
        let registry = registry_of(x.member(REGISTRY))?;
        Some(Chain {
            chain_id,
            standing,
            name: match x.member(NAME) {
                Some(Value::Str(s)) if !s.trim().is_empty() => Some(s.clone()),
                _ => None,
            },
            registry,
            from_block,
            revocations: registry_of(x.member(REVOCATIONS)),
            book: registry_of(x.member(BOOK)),
            nodes: texts(x.member(NODES)),
            rest: texts(x.member(REST)),
            log_indexes: texts(x.member(LOG_INDEXES)),
            log_indexes_seeded: texts(x.member(LOG_INDEXES_SEEDED)),
            nodes_seeded: texts(x.member(NODES_SEEDED)),
        })
    }
}

pub fn spec_of(chain: u64, url: &str) -> String {
    format!("{chain}={url}")
}

pub fn node_of(spec: &str) -> Option<(u64, String)> {
    let (c, url) = spec.split_once('=')?;
    let chain: u64 = c.trim().parse().ok()?;
    Some((chain, url.trim().to_string()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Earlier {
    pub chain_id: u64,
    pub registry: [u8; 20],
    pub from_block: u64,
}

fn registry_of(v: Option<&Value>) -> Option<[u8; 20]> {
    match v {
        Some(Value::Str(s)) => {
            let low = s.trim().to_ascii_lowercase();
            if zikaron::hexfmt::is_hex20(&low) {
                zikaron::hexfmt::decode(&low).and_then(|b| <[u8; 20]>::try_from(b.as_slice()).ok())
            } else {
                None
            }
        }
        _ => None,
    }
}

pub fn put(list: &mut Vec<Chain>, c: Chain) {
    if c.standing == Standing::Write {
        list.retain(|x| x.standing != Standing::Write || x.chain_id == c.chain_id);
    }
    match list.iter_mut().find(|x| x.chain_id == c.chain_id) {
        Some(x) => *x = c,
        None => list.push(c),
    }
}

pub fn holds(list: &[Chain], chain_id: u64, registry: &[u8; 20]) -> bool {
    list.iter().any(|c| c.chain_id == chain_id && c.registry == *registry)
}

pub fn has_chains(v: &Value) -> bool {
    matches!(v.member(CHAINS), Some(Value::Arr(_)))
}

pub fn chains_of(v: &Value) -> Vec<Chain> {
    if let Some(Value::Arr(a)) = v.member(CHAINS) {
        let mut out: Vec<Chain> = Vec::new();
        for c in a.iter().filter_map(Chain::of_value) {
            if out.iter().any(|x| x.chain_id == c.chain_id) {
                continue;
            }
            let c = if c.standing == Standing::Write && out.iter().any(|x| x.standing == Standing::Write) { Chain { standing: Standing::Earlier, ..c } } else { c };
            out.push(c);
        }
        return out;
    }
    legacy_of(v)
}

fn legacy_of(v: &Value) -> Vec<Chain> {
    let specs = texts(v.member(ENDPOINTS));
    let rest = texts(v.member(REST));
    let nodes = |chain: u64| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for (c, u) in specs.iter().filter_map(|s| node_of(s)) {
            if c == chain && !u.is_empty() && !out.contains(&u) {
                out.push(u);
            }
        }
        out
    };
    let mut out: Vec<Chain> = Vec::new();
    if let (Some(Value::Int(chain_id)), Some(registry)) = (v.member(CHAIN_ID), registry_of(v.member(REGISTRY))) {
        let from_block = match v.member(FROM_BLOCK) {
            Some(Value::Int(n)) => *n,
            _ => 0,
        };
        out.push(Chain { nodes: nodes(*chain_id), rest: rest.clone(), ..Chain::new(*chain_id, Standing::Write, registry, from_block) });
    }
    if let Some(Value::Arr(a)) = v.member(EARLIER) {
        for x in a {
            let (Some(Value::Int(chain_id)), Some(Value::Int(from_block)), Some(registry)) = (x.member(CHAIN_ID), x.member(FROM_BLOCK), registry_of(x.member(REGISTRY))) else {
                continue;
            };
            if out.iter().any(|c| c.chain_id == *chain_id) {
                continue;
            }
            out.push(Chain { nodes: nodes(*chain_id), rest: rest.clone(), ..Chain::new(*chain_id, Standing::Earlier, registry, *from_block) });
        }
    }
    out
}

pub fn watch_rows(list: &mut Vec<Chain>, rows: &[crate::readnets::Row]) {
    for r in rows {
        if list.iter().any(|c| c.chain_id == r.chain_id) {
            continue;
        }
        let mut nodes: Vec<String> = Vec::new();
        for u in &r.nodes {
            if !nodes.contains(u) {
                nodes.push(u.clone());
            }
        }
        list.push(Chain { name: r.name.clone(), nodes, ..Chain::new(r.chain_id, Standing::Watch, r.registry, r.from_block) });
    }
}

pub fn chains_value(list: &[Chain]) -> Value {
    Value::Arr(list.iter().map(Chain::value).collect())
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ground {
    pub list: Vec<Chain>,
    pub publish: Option<String>,
    pub rest_on: bool,
    pub log_asks: Option<u64>,
}

impl Ground {
    pub fn write(&self) -> Option<&Chain> {
        self.list.iter().find(|c| c.standing == Standing::Write)
    }

    pub fn chain_id(&self) -> Option<u64> {
        self.write().map(|c| c.chain_id)
    }

    pub fn registry(&self) -> Option<[u8; 20]> {
        self.write().map(|c| c.registry)
    }

    pub fn from_block(&self) -> u64 {
        self.write().map_or(0, |c| c.from_block)
    }

    pub fn of(&self, chain: u64) -> Option<&Chain> {
        self.list.iter().find(|c| c.chain_id == chain)
    }

    pub fn all(&self) -> &[Chain] {
        &self.list
    }

    pub fn earlier(&self) -> Vec<Earlier> {
        self.list.iter().filter(|c| c.standing == Standing::Earlier).map(|c| Earlier { chain_id: c.chain_id, registry: c.registry, from_block: c.from_block }).collect()
    }

    pub fn other_chains(&self) -> Vec<u64> {
        self.list.iter().filter(|c| c.standing == Standing::Earlier).map(|c| c.chain_id).collect()
    }

    pub fn window_of(&self, chain: u64) -> Option<([u8; 20], u64)> {
        self.list.iter().find(|c| c.chain_id == chain && c.standing.anchors()).map(|c| (c.registry, c.from_block))
    }

    pub fn chains(&self) -> Vec<u64> {
        let mut out: Vec<u64> = self.chain_id().into_iter().collect();
        out.extend(self.other_chains());
        out
    }

    pub fn rest_asked(&self, chain: u64) -> &[String] {
        match self.of(chain) {
            Some(c) if self.rest_on => &c.rest,
            _ => &[],
        }
    }

    pub fn log_indexes_of(&self, chain: u64) -> &[String] {
        self.of(chain).map_or(&[], |c| c.log_indexes.as_slice())
    }

    pub fn endpoints(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for chain in self.chains() {
            if let Some(c) = self.of(chain) {
                out.extend(c.specs());
            }
        }
        out
    }

    pub fn can_anchor(&self) -> bool {
        self.chain_id().is_some() && self.chains().iter().any(|c| self.of(*c).is_some_and(|x| !x.nodes.is_empty()) || !self.rest_asked(*c).is_empty())
    }
}

pub fn of_settings(v: &Value) -> Ground {
    Ground {
        list: chains_of(v),
        publish: match v.member(PUBLISH) {
            Some(Value::Str(x)) => Some(x.clone()),
            _ => None,
        },
        rest_on: matches!(v.member(REST_ON), Some(Value::Bool(true))),
        log_asks: match v.member(LOG_ASKS) {
            Some(Value::Int(n)) => Some(*n),
            _ => None,
        },
    }
}

pub fn of_settings_on(v: &Value, machine: &[crate::readnets::Row]) -> Ground {
    let mut g = of_settings(v);
    if !has_chains(v) {
        watch_rows(&mut g.list, machine);
    }
    g
}

fn texts(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Arr(a)) => a
            .iter()
            .filter_map(|x| match x {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(t: &[u8]) -> Value {
        zikaron::json::parse(t).ok().expect("json")
    }

    #[test]
    fn an_old_file_reads_as_one_record_a_chain() {
        let v = parse(br#"{"chainId":11155111,"earlier":[{"chainId":1,"fromBlock":5,"registry":"0x1111111111111111111111111111111111111111"},{"chainId":11155111,"fromBlock":9,"registry":"0x2222222222222222222222222222222222222222"},{"chainId":1,"fromBlock":6,"registry":"0x3333333333333333333333333333333333333333"}],"endpoints":["11155111=https://a.example/k","1=https://b.example","10=https://c.example","x",7],"fromBlock":7,"registry":"0x36EA8A857A5FE813429D4D9947000C644A88809A","restApis":["https://api.etherscan.io/v2/api"]}"#);
        let g = of_settings(&v);
        assert_eq!(g.list.len(), 2, "写入链与先前的链各一份,同链的旧窗并进写入链,同链的第二条旧窗不另立");
        let w = g.write().expect("写入链");
        assert_eq!((w.chain_id, w.from_block, w.registry[0]), (11155111, 7, 0x36), "大小写不论,取顶层三格");
        assert_eq!(w.nodes, vec!["https://a.example/k".to_string()], "节点按链号前缀归到各链");
        let e = g.of(1).expect("先前的链");
        assert_eq!((e.standing, e.from_block, e.registry[0], e.nodes.clone()), (Standing::Earlier, 5, 0x11, vec!["https://b.example".to_string()]));
        assert_eq!(g.of(10), None, "不属任何一条链的节点不读");
        assert_eq!((w.rest.len(), e.rest.len()), (1, 1), "不带链的 REST 行套到写入链与先前的写入链各一份");
        assert_eq!(g.endpoints(), vec!["11155111=https://a.example/k".to_string(), "1=https://b.example".to_string()]);
        let none = of_settings(&parse(br#"{"chainId":"1","endpoints":"1=http://a","registry":"0x12"}"#));
        assert_eq!(none, Ground::default(), "形不对的读作没设");
        let bare = of_settings(&parse(br#"{"chainId":1,"endpoints":["1=http://a"]}"#));
        assert_eq!(bare.write(), None, "没有登记合约的链号不成一条链");
    }

    #[test]
    fn the_new_form_reads_back_what_it_wrote_and_keeps_one_record_a_chain() {
        let mut list: Vec<Chain> = Vec::new();
        put(&mut list, Chain { nodes: vec!["https://a.example".into()], revocations: Some([0x44; 20]), book: Some([0x55; 20]), name: Some("私链".into()), rest: vec!["https://r.example/api".into()], ..Chain::new(31337, Standing::Write, [0x11; 20], 3) });
        put(&mut list, Chain::new(10, Standing::Watch, [0x22; 20], 9));
        put(&mut list, Chain::new(1, Standing::Earlier, [0x33; 20], 0));
        let v = Value::Obj(vec![(CHAINS.to_string(), chains_value(&list))]);
        let back = parse(&zikaron::json::canon_bytes(&v));
        assert_eq!(chains_of(&back), list);
        put(&mut list, Chain::new(10, Standing::Write, [0x22; 20], 9));
        assert_eq!(list.iter().filter(|c| c.standing == Standing::Write).count(), 1, "设一条写入链即撤另一条写入链");
        assert_eq!(list.iter().filter(|c| c.chain_id == 10).count(), 1);
        let two = parse(br#"{"chains":[{"chainId":5,"fromBlock":0,"registry":"0x1111111111111111111111111111111111111111","standing":"write"},{"chainId":5,"fromBlock":1,"registry":"0x2222222222222222222222222222222222222222","standing":"watch"},{"chainId":6,"fromBlock":0,"registry":"0x1111111111111111111111111111111111111111","standing":"write"},{"chainId":7,"fromBlock":0,"registry":"0x1111111111111111111111111111111111111111","standing":"other"}]}"#);
        let got = chains_of(&two);
        assert_eq!(got.iter().map(|c| (c.chain_id, c.standing)).collect::<Vec<_>>(), vec![(5, Standing::Write), (6, Standing::Earlier)], "同链取头一份,第二条写入链读作先前的链,认不得的身份不读");
    }

    #[test]
    fn a_file_without_log_index_nodes_reads_them_as_none_and_writes_back_the_same_bytes() {
        let old = br#"{"chains":[{"chainId":1,"fromBlock":5,"nodes":["https://a.example","https://b.example"],"registry":"0x1111111111111111111111111111111111111111","restApis":["https://r.example/api"],"standing":"write"},{"chainId":10,"fromBlock":0,"registry":"0x2222222222222222222222222222222222222222","standing":"watch"}]}"#;
        let list = chains_of(&parse(old));
        assert!(list.iter().all(|c| c.log_indexes.is_empty() && c.log_indexes_seeded.is_empty() && c.nodes_seeded.is_empty()), "every node of an old file is a public node; victim: one whose old settings would start asking a node only for logs");
        let again = zikaron::json::canon_bytes(&Value::Obj(vec![(CHAINS.to_string(), chains_value(&list))]));
        assert_eq!(again, zikaron::json::canon_bytes(&parse(old)), "read and written again, an old file keeps its bytes");
    }

    #[test]
    fn the_log_index_nodes_of_a_chain_read_back_apart_from_its_public_nodes() {
        let c = Chain { nodes: vec!["https://a.example".into()], log_indexes: vec!["https://logs.example/sepolia".into()], log_indexes_seeded: vec!["https://logs.example/sepolia".into(), "https://gone.example/x".into()], nodes_seeded: vec!["https://a.example".into()], ..Chain::new(11_155_111, Standing::Write, [0x11; 20], 3) };
        let v = Value::Obj(vec![(CHAINS.to_string(), chains_value(std::slice::from_ref(&c)))]);
        let back = chains_of(&parse(&zikaron::json::canon_bytes(&v)));
        assert_eq!(back, vec![c.clone()], "every column read back as written");
        let g = Ground { list: back, ..Ground::default() };
        assert_eq!(g.endpoints(), vec!["11155111=https://a.example".to_string()], "the public nodes alone are the chain's endpoints; victim: one whose log index node is asked receipts and counted as a second source");
        assert_eq!(g.log_indexes_of(11_155_111), ["https://logs.example/sepolia".to_string()]);
        assert!(g.log_indexes_of(1).is_empty(), "a chain not kept has none");
        let odd = parse(br#"{"chains":[{"chainId":1,"fromBlock":0,"logIndexes":["https://l.example",7,null],"registry":"0x1111111111111111111111111111111111111111","standing":"write"}]}"#);
        assert_eq!(chains_of(&odd)[0].log_indexes, vec!["https://l.example".to_string()], "members not written as text are left out, as the other columns");
    }

    #[test]
    fn the_machine_table_joins_every_old_home_as_watched_chains() {
        let rows = vec![
            crate::readnets::Row { chain_id: 10, registry: [0x22; 20], from_block: 4, nodes: vec!["https://o.example".into(), "https://o.example".into()], name: None },
            crate::readnets::Row { chain_id: 10, registry: [0x23; 20], from_block: 5, nodes: vec!["https://p.example".into()], name: None },
            crate::readnets::Row { chain_id: 1, registry: [0x24; 20], from_block: 5, nodes: vec!["https://q.example".into()], name: Some("x".into()) },
        ];
        let old = parse(br#"{"chainId":1,"fromBlock":0,"registry":"0x1111111111111111111111111111111111111111"}"#);
        let g = of_settings_on(&old, &rows);
        assert_eq!(g.list.iter().map(|c| (c.chain_id, c.standing, c.registry[0])).collect::<Vec<_>>(), vec![(1, Standing::Write, 0x11), (10, Standing::Watch, 0x22)], "与这处家已有的链同链号的栏不抄,同链两栏取在前的一栏");
        assert_eq!(g.of(10).map(|c| c.nodes.len()), Some(1));
        let test = parse(br#"{"chainId":11155111,"fromBlock":0,"registry":"0x1111111111111111111111111111111111111111"}"#);
        assert_eq!(of_settings_on(&test, &rows).list.iter().map(|c| (c.chain_id, c.standing)).collect::<Vec<_>>(), vec![(11155111, Standing::Write), (10, Standing::Watch), (1, Standing::Watch)], "写入链是 Sepolia 的旧家照别的旧家迁入");
        let new = parse(br#"{"chains":[]}"#);
        assert!(of_settings_on(&new, &rows).list.is_empty(), "已有链集合的家不再读整机表");
    }
}
