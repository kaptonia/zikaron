use crate::reads::ask;
use crate::world::{drive, quoted, said_ours, Ours, World};
use std::time::Duration;
use zikaron_webread::{Came, Question, Reader, Table};

fn table(nodes: &[&str]) -> Table {
    Table { chain: 1, nodes: nodes.iter().map(|n| n.to_string()).collect(), ..Table::default() }
}

fn result(ticket: u64, said: &str) -> Came {
    Came::Answer { status: 200, body: format!(r#"{{"id":{ticket},"jsonrpc":"2.0","result":{said}}}"#).into_bytes() }
}

const CALL: &str = r#"[{"to":"0x01"},"0x40"]"#;

#[test]
fn a_machine_asks_side_by_side_ends_at_two_alike_and_lets_the_rest_go() {
    let action = Reader::new().action(None);
    let mut m = action.ask(&table(&["https://a.test", "https://b.test", "https://c.test"]), ask("eth_call", CALL));
    let t = m.tick(100);
    assert_eq!(t.ask.iter().map(|r| (r.method.as_str(), r.within_ms)).collect::<Vec<_>>(), [("eth_chainId", 5_000); 3]);
    assert_eq!(t.wake_ms, Some(5_100), "woken when the first question runs out");
    assert!(t.done.is_none() && t.drop.is_empty());
    let ids: Vec<u64> = t.ask.iter().map(|r| r.ticket).collect();
    let t = m.answer(ids[0], result(ids[0], "\"0x1\""), 150);
    assert!(t.ask.is_empty());
    assert_eq!(t.wake_ms, Some(3_150), "one answered: the others are waited for three seconds more");
    let t = m.answer(ids[1], result(ids[1], "\"0x1\""), 160);
    assert_eq!(t.drop, [ids[2]], "two alike: the third is let go");
    let next: Vec<(String, String)> = t.ask.iter().map(|r| (r.url.clone(), r.method.clone())).collect();
    assert_eq!(next, [("https://a.test", "eth_call"), ("https://b.test", "eth_call"), ("https://c.test", "eth_chainId")].map(|(u, m)| (u.to_string(), m.to_string())));
    let late = m.answer(ids[2], result(ids[2], "\"0x1\""), 170);
    assert!(late.ask.is_empty() && late.done.is_none(), "an answer to a question let go changes nothing");
    let (a, b) = (t.ask[0].ticket, t.ask[1].ticket);
    m.answer(a, result(a, "\"0x07\""), 180);
    let t = m.answer(b, result(b, "\"0x07\""), 190);
    assert!(said_ours(&t.done.expect("done")).starts_with(r#""0x07" from 2 single=false"#));
    assert_eq!((t.drop.len(), t.wake_ms), (1, None));
    let after = m.tick(99_999);
    assert!(after.done.is_none() && after.ask.is_empty() && after.wake_ms.is_none(), "nothing more once done");
}

#[test]
fn a_question_nobody_answers_ends_by_the_clock_alone() {
    let action = Reader::new().action(None);
    let mut m = action.ask(&table(&["https://a.test"]), ask("eth_call", CALL));
    let mut now = 0;
    let mut t = m.tick(now);
    let mut dropped = Vec::new();
    while t.done.is_none() {
        now = t.wake_ms.expect("always woken while something is out");
        t = m.tick(now);
        dropped.extend(t.drop.iter().copied());
    }
    assert!(said_ours(&t.done.unwrap()).starts_with("NODE_TIMEOUT"));
    assert_eq!((now, dropped.len()), (5_000, 1), "the host is told to let the late question go");
}

#[test]
fn what_no_node_said_in_json_is_named() {
    let said = |came: Came| {
        let action = Reader::new().action(None);
        let mut m = action.ask(&table(&["https://a.test"]), ask("eth_call", CALL));
        let id = m.tick(0).ask[0].ticket;
        let t = m.answer(id, result(id, "\"0x1\""), 1);
        let mut t = m.answer(t.ask[0].ticket, came, 2);
        while t.done.is_none() {
            t = m.tick(t.wake_ms.unwrap());
        }
        said_ours(&t.done.unwrap())
    };
    let body = |b: &str| Came::Answer { status: 200, body: b.as_bytes().to_vec() };
    assert!(said(body("<html>")).starts_with("ANSWER_NOT_JSON"));
    assert!(said(body("{}")).starts_with("CHAIN_SHAPE"));
    assert!(said(body(r#"{"id":999,"jsonrpc":"2.0","result":"0x07"}"#)).starts_with("CHAIN_SHAPE"), "an answer to another question is none to this one");
    assert!(said(Came::Answer { status: 200, body: vec![b' '; zikaron_webread::MAX_ANSWER + 1] }).starts_with("ANSWER_TOO_LONG"));
}

#[test]
fn a_place_that_limits_is_rested_for_every_question_of_the_page() {
    let limited = World::new(1, 2, |a| match a.method {
        "eth_chainId" => (5 * (a.node as u64 + 1), quoted("0x1")),
        _ if a.node == 0 => (10, crate::world::Say::Http(429)),
        _ => (2_000, quoted("0x07")),
    })
    .fresh();
    let mut us = Ours::new(None);
    let mut asked = |wait: u64| {
        us.now += wait;
        us.action = us.reader.action(None);
        let before = limited.our_asks().iter().filter(|(u, m, _)| u.contains("n0") && m == "eth_call").count();
        let mut m = us.action.ask(&limited.table(), ask("eth_call", CALL));
        let o = drive(&limited, &mut m, &mut us.now);
        assert!(said_ours(&o).starts_with(r#""0x07" from 1 single=true"#), "{}", said_ours(&o));
        limited.our_asks().iter().filter(|(u, m, _)| u.contains("n0") && m == "eth_call").count() - before
    };
    assert_eq!(asked(0), 3, "asked, and twice more as the table of waits says");
    assert_eq!(asked(0), 0, "then left to rest, in another action too");
    assert_eq!(asked(1_000), 1, "tried once when the rest ends");
    assert_eq!(asked(0), 0, "and rested twice as long");
}

#[test]
fn a_page_may_ask_several_questions_at_once_with_no_ticket_shared() {
    let action = Reader::new().action(None);
    let t = table(&["https://a.test", "https://b.test"]);
    let (mut a, mut b) = (action.ask(&t, Question::Head), action.ask(&t, ask("eth_call", CALL)));
    let mut ids: Vec<u64> = a.tick(0).ask.iter().chain(&b.tick(0).ask).map(|r| r.ticket).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 4);
}

#[test]
fn a_receipts_wait_ends_within_its_time_and_one_question_more() {
    let action = Reader::new().action(None);
    let mut m = action.ask(&table(&["https://a.test"]), Question::Receipt { tx: [1; 32], wait: Duration::from_secs(8), beats: vec![Duration::from_millis(500)] });
    let id = m.tick(0).ask[0].ticket;
    let mut t = m.answer(id, result(id, "\"0x1\""), 0);
    let mut now = 0;
    while t.done.is_none() {
        now = t.wake_ms.expect("woken");
        t = m.tick(now);
    }
    assert!(said_ours(&t.done.unwrap()).starts_with("Receipt(Unreachable"));
    assert!((8_000..=13_000).contains(&now), "{now}");
}
