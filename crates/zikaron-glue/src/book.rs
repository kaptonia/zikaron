pub use zikaron_ledger::book::*;

use std::collections::{BTreeMap, BTreeSet};
use zikaron::hexfmt;
use zikaron::json::Value;
use zikaron_anchor::scan::Pick;

pub struct Hold<'a> {
    pub grant: &'a [u8],
    pub root: &'a str,
    pub pile: &'a [Vec<u8>],
}

#[derive(Clone, Debug)]
pub struct Decision {
    grant: Vec<u8>,
    root: String,
    pile: Vec<Vec<u8>>,
    prevs: BTreeMap<[u8; 32], Option<[u8; 32]>>,
    retiring: BTreeSet<[u8; 32]>,
    line: BTreeSet<[u8; 32]>,
    carries: bool,
    added: BTreeSet<[u8; 32]>,
}

fn h32(x: &str) -> Option<[u8; 32]> {
    hexfmt::decode(x).and_then(|b| <[u8; 32]>::try_from(b).ok())
}

pub fn decision_set(hold: &Hold) -> Result<Decision, Undecided> {
    let entries: Vec<Entry> = hold.pile.iter().chain(std::iter::once(&hold.grant.to_vec())).filter_map(|b| check(b).ok()).collect();
    let same = |a: &str, b: &str| a.trim_start_matches("0x").eq_ignore_ascii_case(b.trim_start_matches("0x"));
    let continued = entries.iter().any(|g| {
        g.seq == 0
            && g.continues().is_some_and(|(root, id)| {
                same(&root, hold.root) && entries.iter().any(|x| x.closes() && same(&x.id_hex(), &id) && same(&x.author, &g.author))
            })
    });
    if continued {
        return Err(Undecided::Continued);
    }
    let carries = crate::notices::carries(hold.grant);
    if check(hold.grant).is_ok_and(|e| e.law == Law::One) && !carries {
        return Err(Undecided::OldLaw);
    }
    let grant_id = entry_id(hold.grant);
    let two: Vec<&Entry> = entries.iter().filter(|e| e.law == Law::Two).collect();
    let prevs: BTreeMap<[u8; 32], Option<[u8; 32]>> = two.iter().map(|e| (e.id, e.prev.as_deref().and_then(h32))).collect();
    let retiring = two.iter().filter(|e| matches!(e.kind, Kind::Succession | Kind::Migration)).map(|e| e.id).collect();
    let mut line: BTreeSet<[u8; 32]> = prevs.keys().copied().filter(|f| reaches(&prevs, *f, |x| x == grant_id)).collect();
    line.insert(grant_id);
    Ok(Decision { grant: hold.grant.to_vec(), root: hold.root.to_string(), pile: hold.pile.to_vec(), prevs, retiring, line, carries, added: BTreeSet::new() })
}

fn reaches(prevs: &BTreeMap<[u8; 32], Option<[u8; 32]>>, from: [u8; 32], hit: impl Fn([u8; 32]) -> bool) -> bool {
    let mut at = Some(from);
    let mut seen = BTreeSet::new();
    while let Some(x) = at {
        if !prevs.contains_key(&x) || !seen.insert(x) {
            return false;
        }
        if hit(x) {
            return true;
        }
        at = prevs.get(&x).copied().flatten();
    }
    false
}

impl Decision {
    fn tests(&self, hash: &[u8; 32]) -> bool {
        self.retiring.contains(hash) || self.line.contains(hash) || self.added.contains(hash) || (!self.carries && !self.prevs.contains_key(hash))
    }

    pub fn pick(&self) -> Pick {
        pick_of(std::slice::from_ref(self))
    }
}

pub fn pick_of(hops: &[Decision]) -> Pick {
    let hops = hops.to_vec();
    Pick::only(move |hash| hops.iter().any(|d| d.tests(hash)))
}

#[derive(Clone, Debug)]
pub enum Fast {
    Ready(Value),
    More,
}

pub fn fast_input(d: &mut Decision, fragment: &Value) -> Result<Fast, Unread> {
    let input = input_of(&d.root, &d.pile, fragment)?;
    let untested = zikaron_anchor::scan::candidates_in(fragment);
    if untested.is_empty() {
        return Ok(Fast::Ready(input));
    }
    let mut with_grant = d.pile.clone();
    if !with_grant.contains(&d.grant) {
        with_grant.push(d.grant.clone());
    }
    let Some(outcome) = input_of(&d.root, &with_grant, fragment).ok().and_then(|i| zikaron::v2::audit::audit_full(&i)) else {
        return Ok(Fast::Ready(input));
    };
    let report = &outcome.report;
    let ids = |list: &str, member: Option<&str>| -> BTreeSet<[u8; 32]> {
        report.member(list).and_then(Value::as_arr).map(|xs| xs.iter().filter_map(|x| match member { Some(m) => x.member(m), None => Some(x) }).filter_map(Value::as_str).filter_map(h32).collect()).unwrap_or_default()
    };
    let retired = ids("retired", Some("entry_id"));
    let mut have = ids("anchored", Some("entry_id"));
    have.extend(ids("unanchored", None));
    let need: BTreeSet<[u8; 32]> = untested
        .iter()
        .map(|c| c.hash)
        .filter(|h| reaches(&d.prevs, *h, |x| retired.contains(&x)) || (!d.carries && !have.contains(h)))
        .collect();
    if need.is_empty() {
        return Ok(Fast::Ready(input));
    }
    d.added.extend(need);
    Ok(Fast::More)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KitCounts {
    pub kit_id: String,
    pub entries: usize,
    pub files: usize,
    pub proofs: usize,
    pub invalid: usize,
}

pub fn kit_counts(dir: &std::path::Path) -> Result<KitCounts, (String, Option<String>)> {
    use zikaron_kit::v2::dispatch::{read_kit_dir, KitReading};
    match read_kit_dir(dir) {
        KitReading::Kit1(zikaron_kit::kitdir::KitVerdict::Ok { kit_id, entries, files, proofs, invalid }) => {
            Ok(KitCounts { kit_id: hexfmt::encode(&kit_id), entries, files, proofs, invalid: invalid.len() })
        }
        KitReading::Kit1(zikaron_kit::kitdir::KitVerdict::Fail { verdict, subject }) => Err((verdict.as_str().to_string(), subject)),
        KitReading::Kit2(zikaron_kit::v2::kit::KitVerdict::Ok { kit_id, entries, files, invalid, .. }) => Ok(KitCounts { kit_id, entries, files, proofs: 0, invalid: invalid.len() }),
        KitReading::Kit2(zikaron_kit::v2::kit::KitVerdict::Fail { token, subject }) => Err((token.as_str().to_string(), subject)),
    }
}

pub fn kit_verdict(dir: &std::path::Path) -> Result<String, (String, Option<String>)> {
    kit_counts(dir).map(|c| c.kit_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_audit_input_is_put_together_as_the_reading_crate_does() {
        let of = |t: &str| zikaron::json::parse(t.as_bytes()).expect("json");
        for f in [r#"{"anchors":[],"basis":{"chains":[]}}"#, r#"{"anchors":[{"tx":"0x01"}],"basis":{"chains":[{"chainId":1}]},"evidence":[1]}"#, r#"{"anchors":[]}"#, r#"{"basis":{}}"#] {
            let pile = ["0x01".to_string(), "0x02".to_string()];
            assert_eq!(assemble(&of(f), "0xroot", &pile), zikaron_anchor::input::assemble(&of(f), "0xroot", &pile), "victim: a page and a desktop auditing two different inputs: {f}");
        }
    }
}
