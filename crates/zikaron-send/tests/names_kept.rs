use std::any::TypeId;
use std::sync::Arc;

#[allow(unused_imports)]
use zikaron_send::agree::{node_list, scan_tail};
#[allow(unused_imports)]
use zikaron_send::node::{
    address_said, already_held, already_taken, ask, ask_ahead, ask_call, ask_named, ask_named_within, balance, block_time, broadcast_heard, came, caught_up, endpoint_at, enough_for, fee_reading, fees, forget_serving, head_block, head_lag, head_time,
    head_time_now, index_at, index_said, index_table, log_index_in_use, log_indexes_of, next_after, node_why, nodes_of, on_floor, one_ask, one_read, open_each, open_nodes_with, read_index_table, read_index_table_by_default, read_logs_at, refusal_of, route_of,
    said as node_answer_said, said_trouble, say_layers, sayable_all, serving, settings_nodes, take_machine_route, tx_as_held, tx_known, wei, written_of, AsHeld, Endpoint, FeeReading, Got, Https, IndexTable, Kind, Layer, Next, NodeAddr, OneRead, Reading,
    Refusal, Said, Table, Wire, AGAIN_AFTER, FEE_FACTS, FLOOR_TICK, FLOOR_TICKS, HEAD_LAG_MS, HEAVY_ASK, MAX_HEAD_LAG, ONE_ASK, SEND_BACKOFF, TIP_FACTS, TX_FACTS,
};
#[allow(unused_imports)]
use zikaron_send::{node_said, said, Code, Trouble, Why};

#[test]
fn a_program_written_to_the_senders_names_reads_through_the_same_types_and_the_same_one_registration() {
    let alike = [
        (TypeId::of::<Code>(), TypeId::of::<zikaron_anchor::trouble::Code>()),
        (TypeId::of::<Why>(), TypeId::of::<zikaron_anchor::trouble::Why>()),
        (TypeId::of::<Trouble>(), TypeId::of::<zikaron_anchor::trouble::Trouble>()),
        (TypeId::of::<Endpoint>(), TypeId::of::<zikaron_anchor::node::Endpoint>()),
        (TypeId::of::<NodeAddr>(), TypeId::of::<zikaron_anchor::node::NodeAddr>()),
        (TypeId::of::<Reading>(), TypeId::of::<zikaron_anchor::node::Reading>()),
    ];
    assert!(alike.iter().all(|(old, new)| old == new), "victim: a program that reads through one name and sends through the other");
    assert!(open_nodes_with(Arc::new(|_: &str| None)), "the first way given is kept");
    assert!(!zikaron_anchor::node::open_nodes_with(Arc::new(|_: &str| None)), "one registration under both names; victim: a test stand given under one name while the reads under the other dial real nodes");
}
