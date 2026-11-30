use zikaron_send::gate::{on_unread_of, placed_in, Placed};

fn id(n: u8) -> String {
    format!("{n:02x}").repeat(32)
}

fn at(n: u8, chain: u64, sent: bool) -> Placed {
    Placed { id: id(n), chain, sent }
}

#[test]
fn an_entry_whose_anchor_may_be_on_a_chain_not_read_is_held_and_one_known_elsewhere_is_not() {
    let unanchored = vec![id(1), id(2), id(3), id(4), id(5)];
    let placed = vec![at(1, 7, true), at(2, 5, true), at(3, 5, false), at(5, 0, true)];
    assert_eq!(on_unread_of(&unanchored, &[7], &placed), vec![id(1), id(4), id(5)], "anchored on the chain not read, placed nowhere, or on a chain not named: held; sent on a chain read, or queued and not sent: not");
    assert!(on_unread_of(&unanchored, &[], &placed).is_empty(), "every chain read: nothing held");
}

#[test]
fn the_queue_tells_where_each_entry_went_and_whether_it_was_sent() {
    use zikaron_seal::queue::{Block, Queue, Queued, Step};
    let q = Queue {
        chain: 5,
        items: vec![
            Queued { id: format!("0x{}", id(1)), at: 0, step: Step::Queued, chain: 5 },
            Queued { id: format!("0x{}", id(2)), at: 0, step: Step::Submitted { tx: "0x01".into(), chain: 7, nonce: None }, chain: 7 },
        ],
        anchored: vec![(format!("0x{}", id(3)), 7)],
        blocks: vec![Block { id: format!("0x{}", id(4)), tx: "0x02".into(), chain: 5, block: 9 }],
        passed: Vec::new(),
    };
    assert_eq!(placed_in(&q), vec![at(1, 5, false), at(2, 7, true), at(3, 7, true), at(4, 5, true)]);
}

#[test]
fn an_action_is_held_only_for_the_entries_it_touches() {
    use zikaron_send::gate::Touches;
    let on_unread = vec![id(1), id(2)];
    let held = |t: &Touches| t.held(&on_unread).into_iter().cloned().collect::<Vec<String>>();
    assert_eq!(held(&Touches::All), vec![id(1), id(2)], "an export or a key change touches every entry: held for both");
    assert_eq!(held(&Touches::Only(vec![format!("0x{}", id(2).to_ascii_uppercase())])), vec![id(2)], "an action naming entries is held for those it names, however spelled");
    assert!(held(&Touches::Only(vec![id(3)])).is_empty(), "naming none of them: not held");
    assert!(held(&Touches::None).is_empty(), "sending to the chain written to touches none: a new entry or a carried succession goes out while an earlier chain is down");
}
