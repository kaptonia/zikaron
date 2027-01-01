pub use zikaron_ledger::notices::*;

use zikaron::json::Value;
use zikaron_kit::v2::doc::Accepted;

pub fn asked_for(grants: &[&[u8]]) -> zikaron_anchor::scan::NoticesFor {
    let h20 = |x: &str| zikaron::hexfmt::decode(x).and_then(|b| <[u8; 20]>::try_from(b).ok());
    let mut asked = zikaron_anchor::scan::NoticesFor::default();
    for g in grants {
        let Some((a, _)) = read(g) else { continue };
        let id = zikaron::cryptox::sha256(g);
        if !asked.grants.contains(&id) {
            asked.grants.push(id);
        }
        let author = match &a {
            Accepted::V1(e) => e.author.clone(),
            Accepted::V2(e) => e.author.clone(),
        };
        if let Some(k) = h20(&author).filter(|k| !asked.keys.contains(k)) {
            asked.keys.push(k);
        }
        let ledger = a.body().member("ledger").and_then(Value::as_str).map(str::to_string).unwrap_or(author);
        if let Some(r) = h20(&ledger).filter(|r| !asked.roots.contains(r)) {
            asked.roots.push(r);
        }
    }
    asked.grants.sort_unstable();
    asked.keys.sort_unstable();
    asked.roots.sort_unstable();
    asked
}

pub fn registries_of(sites: &zikaron_anchor::revoke::Sites, registry: &str) -> Vec<String> {
    match zikaron::hexfmt::decode(registry).and_then(|b| <[u8; 20]>::try_from(b).ok()) {
        Some(r) => sites.registries(&[r]).iter().map(|a| zikaron::hexfmt::encode(a)).collect(),
        None => {
            let mut out = vec![registry.to_ascii_lowercase()];
            out.extend(sites.revocations.map(|a| zikaron::hexfmt::encode(&a)));
            out.sort();
            out.dedup();
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTRACT: &str = "0x506e536d4b463f48bb053fe7c3df265bc21b02fe";

    #[test]
    fn the_registries_hold_the_revocation_contract_where_it_stands() {
        assert_eq!(registries_of(&zikaron_anchor::revoke::Sites::table(11_155_111), "0xAB00000000000000000000000000000000000000"), vec![CONTRACT.to_string(), "0xab00000000000000000000000000000000000000".to_string()], "ascending");
        assert_eq!(registries_of(&zikaron_anchor::revoke::Sites::table(11_155_111), "0x0100000000000000000000000000000000000000"), vec!["0x0100000000000000000000000000000000000000".to_string(), CONTRACT.to_string()]);
        assert_eq!(registries_of(&zikaron_anchor::revoke::Sites::table(11_155_111), CONTRACT), vec![CONTRACT.to_string()]);
        assert_eq!(registries_of(&zikaron_anchor::revoke::Sites::table(31_337), "0xab00000000000000000000000000000000000000"), vec!["0xab00000000000000000000000000000000000000".to_string()]);
    }
}
