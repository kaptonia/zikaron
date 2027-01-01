#[allow(dead_code)]
#[path = "../alongside/world.rs"]
mod world;

#[path = "../alongside/tables.rs"]
mod tables;

mod reads {
    use crate::world::{quoted, Ask, Say};
    use zikaron_webread::{How, Question};

    pub fn chain_id(a: &Ask, chain: u64) -> (u64, Say) {
        (10 * (a.node as u64 + 1), quoted(&format!("0x{chain:x}")))
    }

    pub fn ask(method: &str, params: &str) -> Question {
        Question::Ask { method: method.into(), params: zikaron::json::parse(params.as_bytes()).expect("params"), how: How::default() }
    }
}

#[test]
fn nodes_that_limit_are_waited_out_alike_with_the_waits_at_their_full_length() {
    assert_eq!(*world::WAITS.get_or_init(|| None), None);
    tables::tables(6, true);
}
