use zikaron_ethbridge::table as eb;

pub fn targets(home: &[u64], from: u64) -> Vec<u64> {
    eb::targets(from).into_iter().filter(|t| home.contains(t)).collect()
}

pub fn to_of(home: &[u64], from: u64) -> Option<u64> {
    let tos = eb::targets(from);
    tos.iter().copied().find(|t| home.contains(t)).or_else(|| tos.first().copied())
}

pub fn to_op_only(home: &[u64], from: u64) -> bool {
    targets(home, from) == [eb::TO_OP.to]
}

pub fn arb(from: u64, to: u64) -> bool {
    eb::lane(from, to).is_some_and(|l| l.bridge.kind == eb::BridgeKind::Arb)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetRow {
    From(u64),
    To(u64),
    Route(u64),
    Arrive { arb: bool },
    Txs(u64),
    Wait,
    TwoMore { from: u64, to: u64 },
}

pub fn sheet(from: u64, to: u64) -> [SheetRow; 5] {
    if zikaron_ethbridge::table::withdraw_lane(from, to).is_some() {
        return [SheetRow::From(from), SheetRow::To(to), SheetRow::Route(from), SheetRow::Wait, SheetRow::TwoMore { from, to }];
    }
    [SheetRow::From(from), SheetRow::To(to), SheetRow::Route(to), SheetRow::Arrive { arb: arb(from, to) }, SheetRow::Txs(from)]
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    pub head: String,
    pub sub: String,
    pub mark: LineMark,
    pub keys: Vec<LineKey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineMark {
    Busy,
    Ok,
    Warn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineKey {
    pub word: String,
    pub primary: bool,
    pub why: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_entry_points_at_a_chain_in_the_home_first_and_lists_only_chains_in_the_home() {
        assert_eq!(targets(&[1, 42_161, 10], 1), vec![10, 42_161], "victim: a deposit offered to a chain this home does not hold");
        assert_eq!(to_of(&[1, 42_161], 1), Some(42_161));
        assert_eq!(to_of(&[1], 1), Some(10), "with no target at home the entry names the first lane and is refused for it");
        assert_eq!(to_of(&[10], 10), None, "no lane leaves an L2");
        assert!(to_op_only(&[1, 10], 1));
        assert!(!to_op_only(&[1, 10, 42_161], 1));
        assert_eq!(targets(&[11_155_111], 11_155_111), Vec::<u64>::new(), "the test net lane is lit only when the home holds both chains");
        assert_eq!(targets(&[11_155_111, 11_155_420], 11_155_111), vec![11_155_420]);
        assert_eq!(sheet(1, 42_161)[3], SheetRow::Arrive { arb: true });
        assert_eq!(sheet(1, 10)[3], SheetRow::Arrive { arb: false });
    }
}
