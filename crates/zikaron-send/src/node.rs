pub use zikaron_anchor::node::{
    address_said, AGAIN_AFTER, already_held, already_taken, AsHeld, ask, ask_ahead, ask_call, ask_named,
    ask_named_within, balance, block_time, broadcast_heard, came, caught_up, Endpoint, endpoint_at,
    enough_for, FEE_FACTS, fee_reading, FeeReading, fees, FLOOR_TICK, FLOOR_TICKS, forget_serving, Got,
    head_block, head_lag, HEAD_LAG_MS, head_time, head_time_now, HEAVY_ASK, Https, index_at, index_said,
    IndexTable, Kind, Layer, MAX_HEAD_LAG, Next, next_after, node_why, NodeAddr, on_floor, ONE_ASK, one_ask,
    one_read, OneRead, open_each, open_nodes_with, read_index_table, read_index_table_by_default,
    read_logs_at, Reading, Refusal, refusal_of, Said, said, said_trouble, say_layers, sayable_all,
    SEND_BACKOFF, serving, stand_together, Table, TIP_FACTS, tx_as_held, TX_FACTS, tx_known, wei, Wire,
};
pub(crate) use zikaron_anchor::node::{each_node, two_places, Open};

pub fn nodes_of(g: &zikaron_seal::ground::Ground, chain: u64) -> Vec<Endpoint> {
    let mut out: Vec<Endpoint> = g.of(chain).map(|c| c.specs().iter().filter_map(|spec| Endpoint::parse(spec)).collect()).unwrap_or_default();
    out.extend(g.rest_asked(chain).iter().map(|b| Endpoint { chain, url: NodeAddr::rest(b, chain) }));
    out
}

fn preset_index(c: &zikaron_seal::ground::Chain, url: &str) -> bool {
    c.log_indexes_seeded.iter().any(|s| s == url) || zikaron_anchor::deploy::preset_index(c.chain_id, &c.registry, url).is_some()
}

pub fn log_index_in_use(c: &zikaron_seal::ground::Chain, url: &str) -> bool {
    !preset_index(c, url) || zikaron_anchor::deploy::keeps_its_nodes(c.chain_id, &c.registry, &c.nodes)
}

pub fn log_indexes_of(g: &zikaron_seal::ground::Ground) -> Vec<(u64, String)> {
    let mut out: Vec<(u64, String)> = Vec::new();
    for c in g.all() {
        for u in &c.log_indexes {
            if log_index_in_use(c, u) && zikaron_net::parse(u).is_some() && !out.iter().any(|(x, y)| *x == c.chain_id && y == u) {
                out.push((c.chain_id, u.clone()));
            }
        }
    }
    out
}

pub fn index_table(g: &zikaron_seal::ground::Ground) -> IndexTable {
    let mut t = IndexTable::default();
    for c in g.all() {
        for u in &c.log_indexes {
            if zikaron_net::parse(u).is_none() || t.nodes.iter().any(|(x, y)| *x == c.chain_id && y == u) {
                continue;
            }
            let seeded = preset_index(c, u);
            if seeded && !zikaron_anchor::deploy::preset_registry(c.chain_id, &c.registry) {
                continue;
            }
            t.nodes.push((c.chain_id, u.clone()));
            if seeded {
                t.seeded.push((c.chain_id, u.clone()));
            }
        }
    }
    t
}

pub fn written_of(g: &zikaron_seal::ground::Ground, chain: u64) -> Vec<String> {
    nodes_of(g, chain).into_iter().map(|e| e.url.for_transport().to_string()).collect()
}

pub fn settings_nodes(g: &zikaron_seal::ground::Ground) -> Vec<Endpoint> {
    zikaron_anchor::action::take_asks_cap(g.log_asks.unwrap_or(zikaron_anchor::action::ASKS_DEFAULT));
    let mut out: Vec<Endpoint> = g.endpoints().iter().filter_map(|spec| Endpoint::parse(spec)).collect();
    for chain in g.chains() {
        out.extend(g.rest_asked(chain).iter().map(|b| Endpoint { chain, url: NodeAddr::rest(b, chain) }));
    }
    out
}

pub fn route_of(proxy: Option<&str>) -> zikaron_net::Choice {
    use zikaron_seal::machine::proxy::{NONE, SYSTEM};
    match proxy.map(str::trim) {
        None | Some(SYSTEM) => zikaron_net::Choice::System,
        Some(NONE) => zikaron_net::Choice::Off,
        Some(p) => zikaron_net::proxy_of(p).map(zikaron_net::Choice::Manual).unwrap_or(zikaron_net::Choice::System),
    }
}

pub fn take_machine_route(proxy: Option<&str>) {
    zikaron_net::follow_the_system();
    zikaron_net::set_choice(route_of(proxy));
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::Arc;

    #[test]
    fn a_seeded_log_index_node_is_read_while_the_chain_reads_a_public_node_and_one_added_by_hand_always() {
        use zikaron_seal::ground::{Chain, Ground, Standing};
        let row = zikaron_anchor::deploy::ROWS.iter().find(|r| r.name == "sepolia").expect("the row");
        let registry: [u8; 20] = zikaron::hexfmt::decode(row.registry).and_then(|b| b.try_into().ok()).expect("an address");
        let (seeded, own) = (row.log_indexes[0].to_string(), "http://127.0.0.1:9/logs".to_string());
        let chain = |nodes: Vec<String>| Chain { nodes, log_indexes: vec![seeded.clone(), own.clone()], log_indexes_seeded: vec![seeded.clone()], ..Chain::new(row.chain_id, Standing::Write, registry, row.from_block) };
        let read = |c: &Chain| log_indexes_of(&Ground { list: vec![c.clone()], ..Ground::default() }).into_iter().map(|(_, u)| u).collect::<Vec<_>>();
        let preset: Vec<String> = row.nodes.iter().map(|u| u.to_string()).collect();
        let forms = [
            ("every node a preset one", preset.clone(), vec![seeded.clone(), own.clone()]),
            ("one preset node beside one on this machine", vec![preset[1].clone(), "http://127.0.0.1:8545".into()], vec![seeded.clone(), own.clone()]),
            ("the owner's own public node alone", vec!["https://own.example/v1".into()], vec![seeded.clone(), own.clone()]),
            ("the owner's own public node beside one on this machine", vec!["http://127.0.0.1:8545".into(), "https://own.example".into()], vec![seeded.clone(), own.clone()]),
            ("a node on this machine alone", vec!["http://127.0.0.1:8545".into()], vec![own.clone()]),
            ("a node on this machine by name", vec!["http://localhost:8545".into()], vec![own.clone()]),
            ("nodes on a private network", vec!["http://192.168.1.7:8545".into(), "http://10.0.0.3:8545".into()], vec![own.clone()]),
            ("a node in a container of this machine", vec!["http://anvil:8545".into()], vec![own.clone()]),
            ("the nodes put back to the preset ones", preset.clone(), vec![seeded.clone(), own.clone()]),
        ];
        for (form, nodes, want) in forms {
            let c = chain(nodes);
            assert_eq!(read(&c), want, "{form}; victim: one with a public node of their own whose wide log reads that node refuses, and one on a fork or a private network at the preset chain id whose own anchors would read as not on chain");
            assert_eq!(log_index_in_use(&c, &own), true, "{form}: one added by hand is the owner's own");
            assert_eq!(c.log_indexes.len(), 2, "{form}: the list keeps both");
        }
        let other = Chain { registry: [0x77; 20], ..chain(preset) };
        assert_eq!(read(&other), vec![own.clone()], "a custom registry on the preset chain id is no chain this build knows");
    }

    #[test]
    fn a_seeded_log_index_node_is_read_only_when_the_table_of_that_read_holds_a_public_node() {
        use zikaron_seal::ground::{Chain, Ground, Standing};
        let row = zikaron_anchor::deploy::ROWS.iter().find(|r| r.name == "sepolia").expect("the row");
        let registry: [u8; 20] = zikaron::hexfmt::decode(row.registry).and_then(|b| b.try_into().ok()).expect("an address");
        let (seeded, own) = (row.log_indexes[0].to_string(), "http://127.0.0.1:9/logs".to_string());
        let kept = Chain { nodes: row.nodes.iter().map(|u| u.to_string()).collect(), log_indexes: vec![seeded.clone(), own.clone()], log_indexes_seeded: vec![seeded.clone()], ..Chain::new(row.chain_id, Standing::Write, registry, row.from_block) };
        let table = |urls: &[&str]| zikaron_anchor::settled::nodes_of(urls.iter().map(|u| zikaron_anchor::endpoints::place_of(u)).collect::<Vec<_>>().iter().map(String::as_str));
        let _a = zikaron_anchor::action::open(None);
        read_index_table(index_table(&Ground { list: vec![kept.clone()], ..Ground::default() }));
        let forms = [
            ("a read on the preset nodes the settings keep", table(&[row.nodes[0], row.nodes[1]]), vec![seeded.clone(), own.clone()]),
            ("a read on one preset node beside one on this machine", table(&[row.nodes[1], "http://127.0.0.1:8545"]), vec![seeded.clone(), own.clone()]),
            ("a read on an inline public node of the owner's", table(&["https://own.example/v1"]), vec![seeded.clone(), own.clone()]),
            ("a read on inline nodes of this machine while the settings keep the preset ones", table(&["http://127.0.0.1:8545", "http://127.0.0.1:8546"]), vec![own.clone()]),
            ("a read on an inline node of a private network", table(&["http://192.168.1.7:8545"]), vec![own.clone()]),
        ];
        for (form, t, want) in forms {
            assert_eq!(zikaron_anchor::action::log_indexes_of(row.chain_id, &t), want, "{form}; victim: one on a fork, a private network or a local stand-in at the preset chain id whose logs would come from the real chain");
        }
        let other = Chain { registry: [0x77; 20], ..kept };
        let t = index_table(&Ground { list: vec![other], ..Ground::default() });
        assert_eq!(t.nodes, vec![(row.chain_id, own.clone())], "a custom registry on the preset chain id takes no preset log index node");
    }

    pub(crate) fn node(answer: fn(&str, usize) -> String) -> (String, Arc<std::sync::Mutex<Vec<String>>>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
        let url = format!("http://{}", l.local_addr().expect("addr"));
        let asked = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let log = asked.clone();
        std::thread::spawn(move || {
            for s in l.incoming().flatten() {
                let log = log.clone();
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
                    let n = {
                        let mut l = log.lock().unwrap();
                        let n = l.iter().filter(|m| **m == method).count();
                        l.push(method.clone());
                        n
                    };
                    let body = format!("{{\"id\":{id},\"jsonrpc\":\"2.0\",{}}}", answer(&method, n));
                    let _ = s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
                });
            }
        });
        (url, asked)
    }

    pub(crate) fn times(asked: &Arc<std::sync::Mutex<Vec<String>>>, method: &str) -> usize {
        asked.lock().unwrap().iter().filter(|m| *m == method).count()
    }
}
