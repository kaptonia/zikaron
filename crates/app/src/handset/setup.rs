use zikaron::json::Value;

use crate::chainpages as cp;
use crate::lang::t;
use crate::shell::Shell;
use crate::shown::{self, b, len, list, obj, opt, s, text};
use crate::task::Kind;

pub fn with_checksum(address: &str) -> Option<String> {
    let low = address.trim().to_ascii_lowercase();
    let hex = low.strip_prefix("0x").filter(|_| zikaron::hexfmt::is_hex20(&low))?;
    let sum = zikaron::cryptox::keccak256(hex.as_bytes());
    let up = |i: usize| (sum[i / 2] >> (if i.is_multiple_of(2) { 4 } else { 0 })) & 0xf >= 8;
    Some(format!("0x{}", hex.chars().enumerate().map(|(i, c)| if up(i) { c.to_ascii_uppercase() } else { c }).collect::<String>()))
}

fn contracts(cells: &mut [String], change: impl Fn(usize, &str) -> Option<String>) {
    for (i, c) in cells.iter_mut().enumerate().skip(cp::CONTRACTS) {
        if let Some(x) = change(i, c) {
            *c = x;
        }
    }
}

fn plain(cells: &[String]) -> Vec<String> {
    let mut out = cells.to_vec();
    contracts(&mut out, |_, c| with_checksum(c).map(|_| c.trim().to_ascii_lowercase()));
    out
}

fn dressed(mut cells: Vec<String>) -> Vec<String> {
    contracts(&mut cells, |_, c| with_checksum(c));
    cells
}

pub fn blank() -> Vec<String> {
    dressed(blank_cells())
}

fn blank_cells() -> Vec<String> {
    cp::blank(&crate::own::Contract::ALL.iter().map(|k| crate::own::prefilled(*k, "")).collect::<Vec<_>>())
}

pub fn presets() -> Vec<(String, Vec<String>)> {
    crate::deploy::of_kind(crate::deploy::Kind::Preset).map(|d| (t(d.label).to_string(), dressed(crate::own::preset_cells(d)))).collect()
}

pub fn typed(mut cells: Vec<String>, at: usize, given: &str) -> Vec<String> {
    cells.resize(cp::CONTRACTS + crate::own::Contract::ALL.len(), String::new());
    if at >= cells.len() {
        return cells;
    }
    let before = cells.clone();
    cells = plain(&cells);
    let edited = crate::own::index_edited(&cells);
    let was = std::mem::replace(&mut cells[at], given.to_string());
    if at == cp::CHAIN {
        crate::own::refill(&mut cells, &was);
    }
    if at != cp::INDEXES && !edited {
        cells[cp::INDEXES] = crate::own::index_prefilled(&cells);
    }
    contracts(&mut cells, |i, c| if i == at { None } else if before[i].trim().eq_ignore_ascii_case(c) { Some(before[i].clone()) } else { with_checksum(c) });
    cells
}

pub fn cells_out(sh: &Shell, cells: &[String]) -> Value {
    let cells = &plain(cells);
    let seen = shown::seen(sh);
    let judged = seen.own_chain_judged(cells);
    let labels = crate::own::Contract::ALL.iter().map(|k| t(k.label()).to_string());
    obj(vec![
        ("wanted", list(seen.own_chain_wanted(cells), len)),
        ("labels", list(labels, s)),
        ("judged", opt(judged, |v| list(v, |x| obj(vec![("ok", b(x.is_none())), ("why", text(x))])))),
        ("said", text(seen.own_chain_said(cells))),
        ("landed", b(seen.own_chain_landed(cells) && cells.get(cp::CHAIN).and_then(|c| c.trim().parse::<u64>().ok()).is_some_and(|c| sh.settings.chain_id() == Some(c)))),
        ("cleared", b(crate::own::index_edited(cells) && !crate::own::index_preset_in(cells) && !crate::own::index_prefilled(cells).is_empty())),
    ])
}

pub fn backup_steps(sh: &Shell) -> Value {
    if !sh.tasks.in_flight(Kind::Backup) {
        return Value::Null;
    }
    let at = crate::task::stage(Kind::Backup).map_or(0, |x| usize::from(x.at));
    obj(vec![("at", len(at)), ("steps", list(shown::words::stage_words(Kind::Backup), |k| s(t(*k))))])
}

pub fn wrong_cells(cells: &[String]) -> Vec<bool> {
    let unknown = super::strangers(cells);
    if cells.iter().all(|c| !c.trim().is_empty()) {
        return unknown;
    }
    unknown.into_iter().zip(cells).map(|(x, c)| x && !crate::cryptx::begins_a_word(c)).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_word_half_typed_is_not_marked_until_every_cell_is_filled() {
        let mut cells = vec![String::new(); 12];
        cells[0] = "aban".to_string();
        cells[1] = "zzz".to_string();
        assert_eq!(super::wrong_cells(&cells)[..2], [false, true]);
        let full: Vec<String> = cells.iter().map(|c| if c.is_empty() { "about".to_string() } else { c.clone() }).collect();
        assert_eq!(super::wrong_cells(&full)[..3], [true, true, false]);
    }

    #[test]
    fn the_contracts_follow_the_chain_typed_until_they_are_edited() {
        use crate::chainpages as cp;
        let own = |chain: &str| crate::own::Contract::ALL.iter().map(|k| super::with_checksum(&crate::own::prefilled(*k, chain)).unwrap_or_default()).collect::<Vec<_>>();
        let blank = super::blank();
        let at = |cells: &[String]| cells[cp::CONTRACTS..cp::CONTRACTS + 3].to_vec();
        let test = super::typed(blank.clone(), cp::CHAIN, "11155111");
        assert_eq!(at(&test), own("11155111"), "victim: one whose test ledger is read from the main chain's contracts");
        let mut edited = super::typed(test, cp::CONTRACTS, "0x01");
        edited = super::typed(edited, cp::CHAIN, "1");
        assert_eq!(edited[cp::CONTRACTS], "0x01", "what was typed stays");
        assert_eq!(super::presets().len(), 2);
        assert_eq!(super::with_checksum("0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed").as_deref(), Some("0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed"));
        assert_eq!(super::with_checksum("0x5aae"), None);
    }
}
