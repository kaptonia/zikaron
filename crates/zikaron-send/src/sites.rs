use zikaron_anchor::revoke::Sites;
use zikaron_seal::ground::{Chain, Ground};

pub fn of(g: &Ground, chain: u64) -> Sites {
    record(g.of(chain), chain)
}

pub fn record(c: Option<&Chain>, chain: u64) -> Sites {
    let t = Sites::table(chain);
    let Some(c) = c else { return t };
    let revocations = c.revocations.or(t.revocations);
    let book = c.book.or(t.book);
    Sites {
        revocations,
        revocations_from: if revocations == t.revocations { t.revocations_from } else { c.from_block },
        book,
        book_from: if book == t.book { t.book_from } else { c.from_block },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zikaron_seal::ground::Standing;

    #[test]
    fn a_homes_record_names_the_contracts_and_the_table_stands_in_where_it_names_none() {
        let t = Sites::table(10);
        assert_eq!(record(None, 10), t, "no record: the table's row");
        let bare = Chain::new(10, Standing::Watch, [0x11; 20], 7);
        assert_eq!(record(Some(&bare), 10), t, "a record naming no contract reads the table's");
        let own = Chain { revocations: Some([0x44; 20]), book: Some([0x55; 20]), ..Chain::new(10, Standing::Watch, [0x11; 20], 7) };
        assert_eq!(record(Some(&own), 10), Sites { revocations: Some([0x44; 20]), revocations_from: 7, book: Some([0x55; 20]), book_from: 7 }, "the record's own addresses, read from its starting block");
        let off = Chain::new(31337, Standing::Write, [0x11; 20], 0);
        assert_eq!(record(Some(&off), 31337), Sites::default(), "a chain of no row and no record of its own has neither");
        let mut g = Ground::default();
        g.list.push(own.clone());
        assert_eq!(of(&g, 10).revocations, Some([0x44; 20]));
        assert_eq!(of(&g, 1), Sites::table(1));
    }
}
