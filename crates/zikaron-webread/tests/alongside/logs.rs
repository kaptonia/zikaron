use crate::reads::chain_id;
use crate::world::{both, both_kept, err, ok, quoted, Ask, Both, Say, World};
use zikaron_webread::scan::{LogFilter, Topic};
use zikaron_webread::Question;

const AT: [u8; 20] = [0x11; 20];

fn log(b: u64, i: usize) -> String {
    format!(r#"{{"address":"0x{}","blockHash":"0x{b:064x}","blockNumber":"0x{b:x}","data":"0x","logIndex":"0x{i:x}","topics":[],"transactionHash":"0x{b:064x}","transactionIndex":"0x0"}}"#, "11".repeat(20))
}

#[derive(Clone)]
struct Node {
    head: u64,
    blocks: Vec<u64>,
    widest: Option<u64>,
    refuses: Option<Say>,
    chain: u64,
    delay: u64,
}

fn node(head: u64, blocks: &[u64]) -> Node {
    Node { head, blocks: blocks.to_vec(), widest: None, refuses: None, chain: 1, delay: 0 }
}

impl Node {
    fn say(&self, a: &Ask) -> Say {
        match a.method {
            "eth_chainId" => quoted(&format!("0x{:x}", self.chain)),
            "eth_blockNumber" => quoted(&format!("0x{:x}", self.head)),
            "eth_getBlockByNumber" => {
                let b = u64::from_str_radix(a.first().trim_start_matches("0x"), 16).unwrap();
                ok(&format!(r#"{{"hash":"0x{b:064x}","number":"0x{b:x}"}}"#))
            }
            "eth_getLogs" => {
                let (from, to) = (a.block("fromBlock"), a.block("toBlock"));
                if let Some(s) = &self.refuses {
                    return s.clone();
                }
                if self.widest.is_some_and(|w| to - from + 1 > w) {
                    return err(-32000, &format!("at most {} blocks per request", self.widest.unwrap()));
                }
                ok(&format!("[{}]", self.blocks.iter().filter(|b| **b <= self.head && (from..=to).contains(*b)).map(|b| log(*b, 0)).collect::<Vec<_>>().join(",")))
            }
            _ => ok("null"),
        }
    }
}

fn world(nodes: Vec<Node>, indexes: Vec<Node>) -> World {
    World::with_index(1, nodes.len(), indexes.len(), move |a| {
        if a.index {
            return (15, indexes[a.node].say(a));
        }
        if a.method == "eth_chainId" && nodes[a.node].chain == 1 {
            return chain_id(a, 1);
        }
        (nodes[a.node].delay + if a.method == "eth_getLogs" { 40 * (a.node as u64 + 1) } else { 12 * (a.node as u64 + 1) }, nodes[a.node].say(a))
    })
}

fn at(from: u64, to: u64) -> Question {
    Question::Logs { filter: LogFilter { addresses: vec![AT], topics: Vec::new() }, from, to }
}

fn anywhere(from: u64, to: u64) -> Question {
    Question::Logs { filter: LogFilter { addresses: Vec::new(), topics: vec![Topic::One([7; 32])] }, from, to }
}

fn each(w: &World, q: &[Question], check: impl Fn(&Both)) {
    for kept in [false, true] {
        check(&both_kept(w, q, kept));
    }
}

fn ends(b: &Both, at: usize, want: &str) {
    assert!(b.said[at].contains(want), "{want}: {}", b.said[at]);
}

#[test]
fn the_index_is_read_first_and_the_nodes_fill_in_what_it_has_not_reached() {
    let blocks = [7, 300, 950, 990];
    let w = world(vec![node(1_000, &blocks), node(1_000, &blocks)], vec![node(900, &blocks)]);
    each(&w, &[at(0, 1_000)], |b| {
        ends(b, 0, "answered=2 agreed=true index=true refused[] missed[]");
        assert_eq!(b.said[0].matches("blockHash").count(), 4, "{}", b.said[0]);
        for n in ["n0", "n1"] {
            let asked: Vec<&str> = b.ours.iter().filter(|(u, m, _)| u.contains(n) && m == "eth_getLogs").map(|(_, _, p)| p.as_str()).collect();
            assert!(matches!(asked.as_slice(), [one] if one.contains(r#""fromBlock":"0x385""#)), "the tail and nothing more: {asked:?}");
        }
        assert_eq!(b.asked("x0", "eth_getLogs"), 1, "the index asked once for both nodes");
    });
    let w = world(vec![node(1_000, &blocks), node(1_000, &blocks)], vec![node(1_000, &blocks)]);
    each(&w, &[at(0, 1_000)], |b| {
        ends(b, 0, "index=true");
        assert_eq!((b.asked("n0", "eth_getLogs"), b.asked("n1", "eth_getLogs")), (0, 0));
    });
}

#[test]
fn a_node_short_of_what_the_index_gave_is_read_as_far_as_it_reaches() {
    let blocks = [7, 300, 950];
    let w = world(vec![node(940, &blocks), node(1_000, &blocks), node(1_000, &blocks)], vec![node(1_000, &blocks)]);
    each(&w, &[at(0, 1_000)], |b| ends(b, 0, "agreed=true index=true"));
}

#[test]
fn an_index_that_does_not_answer_leaves_the_nodes_to_be_asked_whole() {
    let blocks = [7, 300];
    let refusing = |s: Say| Node { refuses: Some(s), ..node(1_000, &blocks) };
    for (index, missed) in [
        (refusing(Say::Http(503)), "HTTP_503"),
        (refusing(Say::Late), "TIMEOUT"),
        (refusing(err(-32000, "busy")), "busy"),
        (refusing(quoted("0x")), "NOT_LOGS"),
        (refusing(ok(&format!("[{}]", log(5_000, 0)))), "NOT_LOGS"),
        (Node { chain: 10, ..node(1_000, &blocks) }, "chain 1 served"),
        (node(0, &blocks), "[] missed[]"),
    ] {
        let w = world(vec![node(1_000, &blocks), node(1_000, &blocks)], vec![index]);
        each(&w, &[at(1, 1_000)], |b| {
            ends(b, 0, "answered=2 agreed=true");
            assert!(b.said[0].contains(missed) || missed == "[] missed[]", "{missed}: {}", b.said[0]);
            assert_eq!(b.asked("n0", "eth_getLogs"), 1);
        });
    }
}

#[test]
fn a_second_index_is_asked_when_the_first_misses() {
    let blocks = [7, 300];
    let w = world(vec![node(1_000, &blocks), node(1_000, &blocks)], vec![Node { refuses: Some(Say::Http(500)), ..node(1_000, &blocks) }, node(1_000, &blocks)]);
    each(&w, &[at(0, 1_000), at(0, 500)], |b| ends(b, 0, "agreed=true index=true refused[] missed[https://"));
}

#[test]
fn a_question_with_no_address_goes_to_the_index_alone_and_to_the_nodes_where_there_is_none() {
    let blocks = [7, 300];
    let nodes = || vec![node(1_000, &blocks), node(1_000, &blocks)];
    each(&world(nodes(), vec![node(1_000, &blocks)]), &[anywhere(0, 1_000)], |b| {
        ends(b, 0, "agreed=true index=true");
        assert_eq!(b.asked("n0", "eth_getLogs") + b.asked("n1", "eth_getLogs"), 0);
    });
    each(&world(nodes(), vec![Node { refuses: Some(Say::Http(500)), ..node(1_000, &blocks) }]), &[anywhere(0, 1_000)], |b| {
        ends(b, 0, "answered=0 agreed=false index=false");
        ends(b, 0, "NO_ADDRESS");
        assert_eq!(b.asked("n0", "eth_getLogs") + b.asked("n1", "eth_getLogs"), 0);
    });
    each(&world(nodes(), Vec::new()), &[anywhere(0, 1_000)], |b| {
        ends(b, 0, "agreed=true index=false");
        assert_eq!(b.asked("n0", "eth_getLogs"), 1);
    });
}

#[test]
fn an_index_behind_is_waited_for_by_a_question_with_no_address() {
    let caught_up = |after: usize| {
        World::with_index(1, 2, 1, move |a| match (a.index, a.method) {
            (true, "eth_blockNumber") => (15, quoted(if a.nth >= after { "0x3e8" } else { "0x3e0" })),
            (true, "eth_chainId") => (15, quoted("0x1")),
            (true, _) => (15, node(1_000, &[7, 996]).say(a)),
            (_, "eth_chainId") => chain_id(a, 1),
            _ => (12 * (a.node as u64 + 1), node(1_000, &[7, 996]).say(a)),
        })
    };
    let b = both(&caught_up(5), &[anywhere(0, 1_000)]);
    ends(&b, 0, "agreed=true index=true");
    let b = both(&caught_up(99), &[anywhere(0, 1_000)]);
    ends(&b, 0, "answered=0 agreed=false");
    ends(&b, 0, "BEHIND 992");
}

#[test]
fn a_refused_window_is_halved_only_when_nobody_answered_it() {
    let blocks = [3, 400, 701, 999];
    let narrow = |w: u64| Node { widest: Some(w), ..node(1_000, &blocks) };
    let w = world(vec![narrow(100), node(1_000, &blocks)], Vec::new());
    each(&w, &[at(0, 999)], |b| {
        ends(b, 0, "answered=1 agreed=false");
        assert_eq!(b.asked("n0", "eth_getLogs"), 2, "asked whole, once more, and not cut: the other read it whole");
    });
    let w = world(vec![narrow(300), Node { refuses: Some(Say::Late), ..node(1_000, &blocks) }], Vec::new());
    each(&w, &[at(0, 999)], |b| {
        ends(b, 0, "answered=1 agreed=false");
        assert_eq!(b.said[0].matches("blockHash").count(), 4);
        assert_eq!(b.asked("n0", "eth_getLogs"), 2 + 1 + 4, "whole twice, once at half, then four at a quarter");
    });
    let w = world(vec![narrow(1), narrow(2)], Vec::new());
    each(&w, &[at(0, 999)], |b| {
        ends(b, 0, "answered=0");
        ends(b, 0, "OVER_ASKS 256 {");
    });
    let w = world(vec![narrow(250), narrow(125)], Vec::new());
    each(&w, &[at(0, 999), at(0, 998)], |b| ends(b, 0, "answered=1"));
    let b = both(&w, &[at(0, 999), at(0, 998)]);
    ends(&b, 1, "answered=1 agreed=false");
}

#[test]
fn a_limit_and_a_break_are_no_reason_to_halve() {
    let blocks = [3, 400];
    for s in [Say::Http(413), Say::Late, Say::Cut("reset"), err(-32005, "rate limit exceeded"), quoted("0x")] {
        let w = world(vec![Node { refuses: Some(s.clone()), ..node(1_000, &blocks) }], Vec::new());
        each(&w, &[at(0, 999)], |b| ends(b, 0, "answered=0 agreed=false"));
    }
}

#[test]
fn nodes_that_part_are_said_to_and_the_first_is_given() {
    let w = world(vec![node(1_000, &[3, 400]), node(1_000, &[3])], Vec::new());
    each(&w, &[at(0, 999)], |b| ends(b, 0, "answered=2 agreed=false"));
    let w = world(vec![node(1_000, &[3]), node(1_000, &[3, 400]), node(1_000, &[3, 400])], Vec::new());
    each(&w, &[at(0, 999)], |b| ends(b, 0, "answered=2 agreed=true"));
    let w = world(vec![node(1_000, &[3])], Vec::new());
    each(&w, &[at(0, 999)], |b| ends(b, 0, "answered=1 agreed=false"));
    each(&w, &[at(9, 3)], |b| ends(b, 0, "[] answered=1"));
}

#[test]
fn eight_members_and_their_order_are_compared_and_no_other() {
    let said = |f: fn(String) -> String| {
        World::new(1, 2, move |a| match a.method {
            "eth_chainId" => chain_id(a, 1),
            _ => (40 * (a.node as u64 + 1), ok(&if a.node == 0 { format!("[{},{}]", log(3, 0), log(3, 1)) } else { f(format!("[{},{}]", log(3, 0), log(3, 1))) })),
        })
    };
    let one = |w: World, agreed: bool| each(&w, &[at(0, 999)], |b| ends(b, 0, &format!("agreed={agreed}")));
    one(said(|l| l.replace("\"data\"", "\"blockTimestamp\":\"0x5\",\"removed\":false,\"data\"")), true);
    one(said(|_| format!("[{},{}]", log(3, 1), log(3, 0))), false);
    for (was, is) in [("\"data\":\"0x\"", "\"data\":\"0x01\""), ("\"logIndex\":\"0x1\"", "\"logIndex\":\"0x2\""), ("\"transactionIndex\":\"0x0\"", "\"transactionIndex\":\"0x00\"")] {
        assert!(log(3, 1).contains(was));
        let is = is.to_string();
        let was = was.to_string();
        let w = World::new(1, 2, move |a| match a.method {
            "eth_chainId" => chain_id(a, 1),
            _ => (40 * (a.node as u64 + 1), ok(&if a.node == 0 { format!("[{}]", log(3, 1)) } else { format!("[{}]", log(3, 1).replace(&was, &is)) })),
        });
        one(w, false);
    }
}

#[test]
fn many_subjects_are_asked_in_groups_and_joined_in_the_order_of_the_chain() {
    let topics: Vec<[u8; 32]> = (0..70u8).map(|i| [i; 32]).collect();
    let w = World::new(1, 2, |a| match a.method {
        "eth_chainId" => chain_id(a, 1),
        _ => (30 * (a.node as u64 + 1), ok(&format!("[{},{}]", log(900 - 100 * a.nth as u64, 0), log(900, a.nth + 1)))),
    });
    let q = Question::Logs { filter: LogFilter { addresses: vec![AT], topics: vec![Topic::Any, Topic::AnyOf(topics)] }, from: 0, to: 1_000 };
    each(&w, &[q.clone()], |b| {
        ends(b, 0, "agreed=true");
        assert_eq!(b.asked("n0", "eth_getLogs"), 3);
    });
}

#[test]
fn a_filter_wholly_of_contracts_with_a_known_first_block_starts_there() {
    let mut w = world(vec![node(60_000_000, &[52_200_000]), node(60_000_000, &[52_200_000])], Vec::new());
    w.chain = 1;
    let registry: [u8; 20] = zikaron::hexfmt::decode(zikaron_anchor::deploy::ROWS[0].registry).unwrap().try_into().unwrap();
    w.deployed = vec![(registry, zikaron_anchor::deploy::ROWS[0].from_block)];
    let q = |addresses: Vec<[u8; 20]>| Question::Logs { filter: LogFilter { addresses, topics: Vec::new() }, from: 0, to: 59_000_000 };
    let from = |b: &Both| b.ours.iter().find(|(_, m, _)| m == "eth_getLogs").map(|(_, _, p)| p.clone()).unwrap();
    each(&w, &[q(vec![registry])], |b| assert!(from(b).contains(&format!(r#""fromBlock":"0x{:x}""#, zikaron_anchor::deploy::ROWS[0].from_block)), "{}", from(b)));
    each(&w, &[q(vec![registry, AT])], |b| assert!(from(b).contains(r#""fromBlock":"0x0""#), "{}", from(b)));
}

#[test]
fn what_was_kept_is_checked_by_its_last_block_and_only_the_rest_is_asked() {
    let blocks = [7, 300, 950, 1_500, 1_990];
    for indexes in [Vec::new(), vec![node(2_000, &blocks)]] {
        let w = world(vec![node(2_000, &blocks), node(2_000, &blocks)], indexes.clone());
        let b = both_kept(&w, &[at(0, 1_000), at(0, 2_000), at(5, 2_000)], true);
        assert_eq!([0, 1, 2].map(|i| b.said[i].matches("blockHash").count()), [3, 5, 5]);
        let shelf = b.shelf.expect("kept");
        assert_eq!(shelf.len(), 1);
        let (_, e) = zikaron_webread::settled::parse_entry(shelf.values().next().unwrap()).expect("reads back");
        assert_eq!((e.from, e.settled, e.logs.len(), e.single_source), (0, 2_000 - 64, 4, !indexes.is_empty()), "no log past the margin is kept");
        assert!(b.ours.iter().any(|(_, m, p)| m == "eth_getBlockByNumber" && p.contains("0x12c")), "the last kept log's block is asked for its hash: {:#?}", b.ours);
    }
}
