use crate::lang::Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wizard,
    Preset,
    TestOnly,
    Legacy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Deployment {
    pub name: &'static str,
    pub label: Key,
    pub kind: Kind,
    pub chain_id: u64,
    pub registry: &'static str,
    pub from_block: u64,
    pub nodes: &'static [&'static str],
    pub log_indexes: &'static [&'static str],
    pub own: crate::own::DeployOwn,
}

pub const KNOWN: [Deployment; crate::own::DEPLOYMENTS.len()] = crate::own::DEPLOYMENTS;

pub const DEFAULT: &str = crate::own::DEPLOY_DEFAULT;

pub const CODE_HASH: &str = crate::own::DEPLOY_CODE_HASH;

pub const CUSTOM: &str = "custom";

pub const UNDECIDED: &str = "undecided";

pub fn named(name: &str) -> Option<&'static Deployment> {
    KNOWN.iter().find(|d| d.name == name)
}

pub fn of_kind(kind: Kind) -> impl Iterator<Item = &'static Deployment> {
    KNOWN.iter().filter(move |d| d.kind == kind)
}

pub fn test_set() -> impl Iterator<Item = &'static Deployment> {
    of_kind(Kind::TestOnly)
}

pub fn test_row() -> Option<&'static Deployment> {
    test_set().next()
}

pub fn test_watched() -> impl Iterator<Item = &'static Deployment> {
    test_set().skip(1)
}

pub fn watched_beside(head: &Deployment) -> Vec<&'static Deployment> {
    match head.kind {
        Kind::Wizard => of_kind(Kind::Preset).collect(),
        Kind::TestOnly => test_watched().collect(),
        Kind::Preset | Kind::Legacy => Vec::new(),
    }
}

pub fn laid_beside(chain_id: u64) -> bool {
    KNOWN.iter().any(|h| watched_beside(h).iter().any(|d| d.chain_id == chain_id))
}

pub fn laid_by(head: &Deployment) -> impl Iterator<Item = u64> {
    std::iter::once(head.chain_id).chain(watched_beside(head).into_iter().map(|d| d.chain_id))
}

pub fn is_test_row(name: &str) -> bool {
    test_set().any(|d| d.name == name)
}

pub fn listed(chain_id: u64) -> bool {
    KNOWN.iter().any(|d| d.chain_id == chain_id)
}

pub fn in_test_set(chain_id: u64) -> bool {
    test_set().any(|d| d.chain_id == chain_id)
}

pub fn as_chosen(name: &str) -> &str {
    match test_row() {
        Some(w) if is_test_row(name) => w.name,
        _ => name,
    }
}

pub fn choices() -> Vec<&'static str> {
    KNOWN.iter().map(|d| d.name).chain(std::iter::once(CUSTOM)).collect()
}

pub fn is_choice(name: &str) -> bool {
    name == CUSTOM || named(name).is_some()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Custom {
    pub name: Option<String>,
    pub chain_id: u64,
    pub registry: crate::key::Address,
    pub from_block: u64,
    pub endpoints: Vec<String>,
    pub revocations: Option<crate::key::Address>,
    pub book: Option<crate::key::Address>,
    pub rest: Vec<String>,
    pub log_indexes: Option<Vec<String>>,
}

#[derive(Clone, Copy, Debug)]
pub enum Network<'a> {
    Known(&'static Deployment),
    Custom(&'a Custom),
}

pub fn resolve<'a>(name: Option<&str>, custom: Option<&'a Custom>) -> Option<Network<'a>> {
    match (name.and_then(named), name, custom) {
        (Some(d), _, _) => Some(Network::Known(d)),
        (None, Some(CUSTOM), Some(c)) => Some(Network::Custom(c)),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cells {
    pub chain: String,
    pub registry: String,
    pub from: String,
    pub endpoints: String,
    pub nodes: String,
}

impl Deployment {
    pub fn registry_address(&self) -> crate::key::Address {
        crate::key::Address::parse(&self.registry.to_lowercase()).expect("已知部署表里的登记合约是一枚合法地址")
    }

    pub fn endpoint_specs(&self) -> Vec<String> {
        specs(self.chain_id, self.nodes)
    }

    pub fn cells(&self) -> Cells {
        Cells {
            chain: self.chain_id.to_string(),
            registry: self.registry.to_ascii_lowercase(),
            from: self.from_block.to_string(),
            endpoints: self.endpoint_specs().join(" "),
            nodes: self.nodes.join("\n"),
        }
    }

    pub fn is(&self, chain_id: Option<u64>, registry: Option<crate::key::Address>, from_block: u64, endpoints: &[String]) -> bool {
        let nodes = |specs: &[String]| -> std::collections::BTreeSet<String> {
            specs.iter().map(|x| crate::chainx::Endpoint::parse(x).map(|e| e.spec()).unwrap_or_else(|| x.clone())).collect()
        };
        chain_id == Some(self.chain_id) && registry == Some(self.registry_address()) && from_block == self.from_block && nodes(endpoints) == nodes(&self.endpoint_specs())
    }
}

fn specs(chain: u64, nodes: &[&str]) -> Vec<String> {
    nodes.iter().map(|u| format!("{chain}={u}")).collect()
}

pub fn of_chain(chain_id: Option<u64>, registry: Option<crate::key::Address>) -> Option<&'static Deployment> {
    KNOWN.iter().find(|d| chain_id == Some(d.chain_id) && registry == Some(d.registry_address()))
}

pub fn same_as_row(chain_id: Option<u64>, registry: Option<crate::key::Address>, from_block: u64, endpoints: &[String]) -> Option<&'static Deployment> {
    KNOWN.iter().find(|d| d.is(chain_id, registry, from_block, endpoints))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_is_well_formed_and_names_are_distinct() {
        for d in KNOWN {
            let _ = d.registry_address();
            assert!(d.nodes.iter().all(|u| u.starts_with("https://")), "公共节点须 TLS");
            assert!(d.nodes.len() >= 2, "至少两家");
            assert!(d.nodes.iter().enumerate().all(|(i, u)| !d.nodes[..i].contains(u)), "各处互不相同");
            assert_ne!(d.name, CUSTOM);
        }
        assert_eq!(choices().last(), Some(&CUSTOM));
        assert!(choices().iter().all(|c| is_choice(c)));
        assert!(named(DEFAULT).is_some());
        let mut names: Vec<&str> = KNOWN.iter().map(|d| d.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), KNOWN.len());
    }

    #[test]
    fn each_kind_is_read_by_its_kind_and_every_name_stays_known() {
        assert_eq!(of_kind(Kind::Wizard).map(|d| d.name).collect::<Vec<_>>(), vec![DEFAULT], "the wizard lists the default row");
        assert_eq!(of_kind(Kind::Preset).map(|d| d.chain_id).collect::<Vec<_>>(), vec![10, 8_453], "OP Mainnet and Base; victim: one looking for Base among the presets");
        assert_eq!(test_row().map(|d| d.chain_id), Some(11_155_111), "test mode writes to Sepolia");
        assert_eq!(test_set().map(|d| d.chain_id).collect::<Vec<_>>(), vec![11_155_111, 11_155_420, 84_532], "test mode is Sepolia, OP Sepolia and Base Sepolia, as the three main chains; victim: one trying Base in test mode");
        assert_eq!(test_watched().map(|d| d.chain_id).collect::<Vec<_>>(), vec![11_155_420, 84_532], "OP Sepolia and Base Sepolia are watched");
        assert!(in_test_set(11_155_111) && in_test_set(11_155_420) && in_test_set(84_532) && !in_test_set(1) && !in_test_set(10) && !in_test_set(8_453));
        assert!(KNOWN.iter().all(|d| listed(d.chain_id)) && !listed(31_337), "a chain of the table is listed; one of the user's own is not");
        assert_eq!((as_chosen("op-sepolia"), as_chosen("sepolia"), as_chosen("mainnet"), as_chosen(CUSTOM)), ("sepolia", "sepolia", "mainnet", CUSTOM), "any row of the set by name is test mode");
        assert_eq!(of_kind(Kind::Legacy).map(|d| d.name).collect::<Vec<_>>(), vec!["arbitrum-one"], "read for old data alone");
        for d in KNOWN {
            assert_eq!(named(d.name), Some(&d), "{} is still known by name", d.name);
        }
        assert!(is_test_row("sepolia") && is_test_row("op-sepolia") && !is_test_row("mainnet") && !is_test_row("op-mainnet"));
    }

    #[test]
    fn a_rows_chain_and_registry_name_it_whatever_its_nodes() {
        for d in KNOWN {
            assert_eq!(of_chain(Some(d.chain_id), Some(d.registry_address())), Some(&d));
            let mut eps = d.endpoint_specs();
            eps.push(format!("{}=https://one-more.example", d.chain_id));
            assert_eq!(same_as_row(Some(d.chain_id), Some(d.registry_address()), d.from_block, &eps), None, "the nodes differ from the row's");
            assert_eq!(of_chain(Some(d.chain_id), Some(d.registry_address())).map(|r| r.name), Some(d.name), "named by its chain all the same");
        }
        let d = &KNOWN[0];
        assert_eq!(of_chain(Some(d.chain_id), Some(crate::key::Address([0x77; 20]))), None, "another registry");
        assert_eq!(of_chain(None, Some(d.registry_address())), None, "no chain");
        assert_eq!(of_chain(Some(424242), Some(d.registry_address())), None, "a chain of no row");
    }

    #[test]
    fn a_network_equal_to_a_row_is_that_row() {
        for d in KNOWN {
            let mut eps = d.endpoint_specs();
            assert_eq!(same_as_row(Some(d.chain_id), Some(d.registry_address()), d.from_block, &eps), Some(&d), "全等即那一行");
            eps.reverse();
            assert_eq!(same_as_row(Some(d.chain_id), Some(d.registry_address()), d.from_block, &eps), Some(&d), "节点不论次序");
            assert_eq!(same_as_row(Some(d.chain_id), Some(d.registry_address()), d.from_block + 1, &eps), None, "起始区块差一格即不是");
            assert_eq!(same_as_row(Some(d.chain_id), Some(d.registry_address()), d.from_block, &eps[..1]), None, "少一处节点即不是");
            assert_eq!(same_as_row(Some(d.chain_id + 1), Some(d.registry_address()), d.from_block, &eps), None, "链号差即不是");
        }
        assert_eq!(same_as_row(None, None, 0, &[]), None);
    }

    #[test]
    fn four_rows_carry_one_log_index_node_and_the_row_is_judged_by_its_public_nodes_alone() {
        let indexed: Vec<(&str, Vec<&str>)> = KNOWN.iter().map(|d| (d.name, d.log_indexes.to_vec())).collect();
        assert_eq!(
            indexed,
            [
                ("mainnet", vec!["https://logs.galeed.xyz/mainnet"]),
                ("sepolia", vec!["https://logs.galeed.xyz/sepolia"]),
                ("arbitrum-one", vec![]),
                ("op-mainnet", vec!["https://logs.galeed.xyz/optimism"]),
                ("base", vec!["https://logs.galeed.xyz/base"]),
                ("op-sepolia", vec!["https://logs.galeed.xyz/op-sepolia"]),
                ("base-sepolia", vec!["https://logs.galeed.xyz/base-sepolia"]),
            ],
            "the four chains the service keeps; Arbitrum One reads as today; victim: one whose wide log reads public nodes refuse"
        );
        for d in KNOWN {
            assert!(d.log_indexes.iter().all(|u| !d.nodes.contains(u)), "{}: a log index node is never one of the public nodes", d.name);
            assert_eq!(same_as_row(Some(d.chain_id), Some(d.registry_address()), d.from_block, &d.endpoint_specs()), Some(&d), "{}: the row is still known by its public nodes", d.name);
        }
        let src = crate::update::source();
        assert!(src.nodes.iter().all(|u| !u.contains("logs.galeed.xyz")), "the update check reads the public nodes alone: {:?}", src.nodes);
    }

    #[test]
    fn a_kept_chain_takes_its_rows_log_index_node_once_and_one_removed_is_not_put_back() {
        let d = named("sepolia").expect("a row");
        let mut c = zikaron_seal::ground::Chain { nodes: vec![d.nodes[1].to_string(), "https://own.example".into()], ..zikaron_seal::ground::Chain::new(d.chain_id, zikaron_seal::ground::Standing::Write, d.registry_address().0, d.from_block) };
        let mut own = zikaron_seal::ground::Chain { nodes: vec!["http://127.0.0.1:8545".into()], ..c.clone() };
        assert!(!crate::own::seed_log_indexes(&mut own) && own.log_indexes.is_empty() && own.log_indexes_seeded.is_empty(), "a chain read through nodes on this machine alone takes none; victim: one on a local fork of the chain whose logs would come from the real chain");
        let mut near = zikaron_seal::ground::Chain { nodes: vec!["http://192.168.1.7:8545".into()], ..c.clone() };
        assert!(!crate::own::seed_log_indexes(&mut near) && near.log_indexes.is_empty(), "nor one read through a private network alone");
        let mut public = zikaron_seal::ground::Chain { nodes: vec!["https://own.example".into()], ..c.clone() };
        assert!(crate::own::seed_log_indexes(&mut public) && public.log_indexes == d.log_indexes, "one read through the owner's own public node takes it; victim: one whose node refuses a wide log read and who is never told of the index");
        assert!(crate::own::seed_log_indexes(&mut c), "an old home's chain takes the row's log index node");
        assert_eq!(c.log_indexes, ["https://logs.galeed.xyz/sepolia".to_string()]);
        assert!(!crate::own::seed_log_indexes(&mut c), "once");
        c.log_indexes.clear();
        assert!(!crate::own::seed_log_indexes(&mut c), "one the owner removed is not put back; victim: one whose removal is undone at each opening");
        assert!(c.log_indexes.is_empty());
        let mut custom = zikaron_seal::ground::Chain { nodes: vec![d.nodes[0].to_string()], ..zikaron_seal::ground::Chain::new(d.chain_id, zikaron_seal::ground::Standing::Write, [0x77; 20], 0) };
        assert!(!crate::own::seed_log_indexes(&mut custom) && custom.log_indexes.is_empty(), "a custom network's chain takes none");
        let arb = named("arbitrum-one").expect("a row");
        let mut a = zikaron_seal::ground::Chain { nodes: vec![arb.nodes[0].to_string()], ..zikaron_seal::ground::Chain::new(arb.chain_id, zikaron_seal::ground::Standing::Watch, arb.registry_address().0, arb.from_block) };
        assert!(!crate::own::seed_log_indexes(&mut a) && a.log_indexes.is_empty(), "a row with none gives none");
    }

    #[test]
    fn a_home_still_on_the_nodes_it_was_shipped_with_gains_the_added_one_once_and_no_other_does() {
        use zikaron_seal::ground::{Chain, Standing};
        for a in zikaron_anchor::deploy::ADDED {
            let d = KNOWN.iter().find(|d| d.chain_id == a.chain_id).expect("a row");
            assert_eq!(d.nodes.last(), Some(&a.node), "{}: a new home has it, last", d.name);
            let with = |nodes: &[&str]| Chain { nodes: nodes.iter().map(|x| x.to_string()).collect(), ..Chain::new(d.chain_id, Standing::Watch, d.registry_address().0, d.from_block) };
            for shipped in a.shipped {
                assert_eq!([shipped.to_vec(), vec![a.node]].concat(), d.nodes, "{}: the table as it was, and the one added", d.name);
                let mut c = with(shipped);
                assert!(crate::own::seed_nodes(&mut c) && c.nodes == d.nodes, "{}; victim: one whose home was made before and who reads through one node when the other is limited", d.name);
                let once = c.clone();
                assert!(!crate::own::seed_nodes(&mut c) && c == once, "once");
                c.nodes.retain(|n| n != a.node);
                assert!(!crate::own::seed_nodes(&mut c) && c.nodes == *shipped, "victim: one who removed it and finds it back at each opening");
                let mut turned = shipped.to_vec();
                turned.rotate_left(1);
                let slashed: Vec<String> = shipped.iter().map(|x| format!("{x}/")).collect();
                for own in [shipped[1..].to_vec(), turned, [shipped.to_vec(), vec!["https://own.example/key"]].concat(), vec!["https://own.example/key"], slashed.iter().map(String::as_str).collect(), Vec::new()] {
                    let mut c = with(&own);
                    assert!(!crate::own::seed_nodes(&mut c) && c == with(&own), "{own:?}; victim: one who chose their own nodes and whose questions go to one they never chose");
                }
                let mut elsewhere = Chain { registry: [0x77; 20], ..with(shipped) };
                assert!(!crate::own::seed_nodes(&mut elsewhere) && elsewhere.nodes == *shipped, "a registry of the owner's own is let be");
            }
            let mut typed = with(&[d.nodes[0], a.node]);
            assert!(crate::own::seed_nodes(&mut typed) && typed.nodes == [d.nodes[0], a.node], "one already there is not put twice");
            let mut s = crate::settings::Settings::default();
            s.put_chain(crate::own::row_watch(d));
            let beside = KNOWN.iter().flat_map(watched_beside).any(|w| w.chain_id == d.chain_id);
            assert_eq!(crate::own::laid_untouched(s.chain(d.chain_id).expect("laid")), beside, "{}: a chain laid beside is still known as laid; victim: one who turns test mode off and keeps its chains", d.name);
            let mut old = with(a.shipped[0]);
            (old.revocations, old.book) = s.chain(d.chain_id).map(|c| (c.revocations, c.book)).expect("laid");
            crate::own::seed_log_indexes(&mut old);
            crate::own::seed_nodes(&mut old);
            assert_eq!(crate::own::laid_untouched(&old), beside, "{}: and so is one laid before, once given the node", d.name);
            let c = s.chain_mut(d.chain_id).expect("laid");
            c.nodes.retain(|n| n != a.node);
            let left = c.nodes.clone();
            assert!(!crate::own::seed_nodes(c) && c.nodes == left, "{}: removed from a new home, not put back; victim: one whose removal leaves the very table shipped before", d.name);
        }
        for d in KNOWN.iter().filter(|d| zikaron_anchor::deploy::ADDED.iter().all(|a| a.chain_id != d.chain_id)) {
            let mut c = Chain { nodes: d.nodes.iter().map(|x| x.to_string()).collect(), ..Chain::new(d.chain_id, Standing::Watch, d.registry_address().0, d.from_block) };
            assert!(!crate::own::seed_nodes(&mut c), "{}: none added", d.name);
        }
    }

    #[test]
    fn a_row_of_three_nodes_is_read_by_all_three() {
        let d = Deployment { nodes: &["https://a.example", "https://b.example", "https://c.example"], ..KNOWN[0] };
        let specs = d.endpoint_specs();
        assert_eq!(specs, ["a", "b", "c"].iter().map(|x| format!("{}=https://{x}.example", d.chain_id)).collect::<Vec<_>>());
        assert_eq!(d.cells().nodes, "https://a.example\nhttps://b.example\nhttps://c.example");
        assert_eq!(d.cells().endpoints, specs.join(" "));
        let mut eps = specs.clone();
        eps.reverse();
        assert!(d.is(Some(d.chain_id), Some(d.registry_address()), d.from_block, &eps), "all three, in any order");
        assert!(!d.is(Some(d.chain_id), Some(d.registry_address()), d.from_block, &specs[..2]), "two of the three is not the row");
    }
}
