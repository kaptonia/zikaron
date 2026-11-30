use crate::names::Field;
use crate::book::{self as entry, Entry, Kind as EntryType};

#[derive(Clone, Debug, Default)]
pub struct Selection {
    pub from: Option<u64>,
    pub to: Option<u64>,
    pub work: Option<String>,
    pub ids: Vec<String>,
}

pub struct Chosen {
    pub items: Vec<Vec<u8>>,
    pub pulled: Vec<String>,
    pub spine: Vec<String>,
}

fn about(e: &Entry, work: &str) -> bool {
    let member = match e.kind {
        EntryType::History => Field::Content,
        EntryType::Grant => Field::Work,
        _ => return false,
    };
    e.body.member(member.as_str()).and_then(|x| x.as_str()) == Some(work)
}

pub fn pull_revocations(read: &[(usize, Entry)], take: &mut Vec<usize>) -> Vec<String> {
    crate::seam_v2();
    let picked: Vec<String> = read
        .iter()
        .filter(|(i, e)| take.contains(i) && e.kind == EntryType::Grant)
        .map(|(_, e)| e.id_hex())
        .collect();
    let mut pulled: Vec<String> = Vec::new();
    for (i, e) in read {
        if take.contains(i) || e.kind != EntryType::Revocation {
            continue;
        }
        let Some(target) = e.body.member(Field::Grant.as_str()).and_then(|x| x.as_str()) else {
            continue;
        };
        if picked.iter().any(|p| p == target) {
            take.push(*i);
            pulled.push(e.id_hex());
        }
    }
    pulled
}

pub fn choose(pile: &[Vec<u8>], sel: &Selection) -> Chosen {
    crate::seam_v2();
    let read: Vec<(usize, Entry)> = pile
        .iter()
        .enumerate()
        .filter_map(|(i, b)| entry::check(b).ok().map(|e| (i, e)))
        .collect();

    let mut take: Vec<usize> = Vec::new();
    let law_now = read.iter().map(|(_, e)| e.law).max();
    let ranged = sel.from.is_some() || sel.to.is_some();
    for (i, e) in &read {
        if ranged && Some(e.law) != law_now {
            continue;
        }
        if let Some(lo) = sel.from {
            if e.seq < lo {
                continue;
            }
        }
        if let Some(hi) = sel.to {
            if e.seq > hi {
                continue;
            }
        }
        if let Some(w) = &sel.work {
            if !about(e, w) {
                continue;
            }
        }
        if !sel.ids.is_empty() && !sel.ids.contains(&e.id_hex()) {
            continue;
        }
        take.push(*i);
    }

    let mut pulled = pull_revocations(&read, &mut take);
    let mut spine = pull_lineage(&read, &mut take);

    take.sort_unstable();
    pulled.sort();
    spine.sort();
    Chosen {
        items: take.iter().map(|i| pile[*i].clone()).collect(),
        pulled,
        spine,
    }
}

pub fn pull_lineage(read: &[(usize, Entry)], take: &mut Vec<usize>) -> Vec<String> {
    crate::seam_v2();
    if take.is_empty() {
        return Vec::new();
    }
    let mut spine: Vec<String> = Vec::new();
    for (i, e) in read {
        if take.contains(i) || !matches!(e.kind, EntryType::Genesis | EntryType::Succession | EntryType::Migration) {
            continue;
        }
        take.push(*i);
        spine.push(e.id_hex());
    }
    spine
}

pub fn read_ledger(root: &str) -> Result<Vec<Vec<u8>>, zikaron_store::codes::Trouble> {
    crate::seam_v2();
    let dir = zikaron_store::ledger::LedgerDir::open(root)?;
    Ok(dir.pile()?.items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use zikaron::hexfmt;
    use zikaron::json::Value;

    const KEY: [u8; 32] = [0x42; 32];

    fn seal(law: entry::Law, seq: u64, prev: Option<&str>, entry_type: &str, body: Value) -> Vec<u8> {
        let me = hexfmt::encode(&zikaron::cryptox::address_of_privkey(&KEY).expect("a key"));
        let sealed = entry::seal::<()>(law, &me, entry_type, seq, prev, body, |pre, domain| {
            let (_, digest) = zikaron::entry::presig_and_digest(pre, domain);
            let (r, s, v) = zikaron::cryptox::sign_digest(&KEY, &digest).ok_or(())?;
            let mut raw = r.to_vec();
            raw.extend_from_slice(&s);
            raw.push(v);
            Ok(hexfmt::encode(&raw))
        });
        match sealed {
            entry::Sealed::Done(e) => e.bytes,
            _ => panic!("sealed"),
        }
    }

    fn history(c: &str) -> Value {
        let mode = Value::Obj(vec![("mark".into(), Value::Str("v1".into())), ("toolchain".into(), Value::Str(format!("0x{}", "0b".repeat(32))))]);
        Value::Obj(vec![("content".into(), Value::Str(format!("0x{}", c.repeat(32)))), ("mode".into(), mode)])
    }

    #[test]
    fn a_range_of_numbers_chooses_in_the_segment_written_now_and_not_in_both() {
        let id = |b: &[u8]| hexfmt::encode(&zikaron::cryptox::sha256(b));
        let g1 = seal(entry::Law::One, 0, None, "genesis", Value::Obj(vec![("statement_md".into(), Value::Str("old".into()))]));
        let a = seal(entry::Law::One, 1, Some(&id(&g1)), "history", history("0a"));
        let g2 = seal(entry::Law::Two, 0, None, "genesis", Value::Obj(vec![("statement_md".into(), Value::Str("new".into()))]));
        let c = seal(entry::Law::Two, 1, Some(&id(&g2)), "history", history("0c"));
        let pile = vec![g1, a.clone(), g2, c.clone()];
        let histories = |got: &Chosen| got.items.iter().filter_map(|b| entry::check(b).ok()).filter(|e| e.kind == EntryType::History).map(|e| e.id_hex()).collect::<Vec<_>>();
        let one = choose(&pile, &Selection { from: Some(1), to: Some(1), ..Default::default() });
        assert_eq!(histories(&one), vec![id(&c)], "#1 of the segment written now, not #1 of the old one");
        let named = choose(&pile, &Selection { ids: vec![id(&a)], ..Default::default() });
        assert_eq!(histories(&named), vec![id(&a)], "an old entry is still chosen by its id");
        let whole = choose(&pile, &Selection::default());
        assert_eq!(histories(&whole).len(), 2, "no range: the whole ledger");
        let old_only = vec![pile[0].clone(), a.clone()];
        assert_eq!(histories(&choose(&old_only, &Selection { from: Some(1), to: Some(1), ..Default::default() })), vec![id(&a)], "a ledger of one segment as before");
    }
}
