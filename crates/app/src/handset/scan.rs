use zikaron::json::Value;

use crate::action::{Action, Applied};
use crate::addressedx::{not_address, Takes};
use crate::key::Address;
use crate::lang::{t, Key};
use crate::shell::Shell;
use crate::shown::{b, obj, s};

pub const CAP: usize = zikaron_kit::tokens::BADGE_CAP;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Any,
    Address,
    AddressOrKey,
    Grant,
    Consent,
}

impl Want {
    pub fn of(word: &str) -> Option<Want> {
        Some(match word {
            "" | "any" => Want::Any,
            "address" => Want::Address,
            "addressOrKey" => Want::AddressOrKey,
            "grant" => Want::Grant,
            "consent" => Want::Consent,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seen {
    Grant { code: String },
    Record { code: String },
    Url { base: String, host: String },
    Address { hex: String, mine: bool },
    Entry { page: &'static str, id: String },
    Consent { text: String },
    Key { hex: String },
    Reading,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum No {
    Empty,
    Long,
    Grant,
    Record,
    Http,
    Id,
    Consent,
    Pay,
    Other,
    NotAddress,
    NotAddressOrKey,
    NotGrant,
    NotConsent,
}

impl No {
    pub fn key(self) -> Key {
        match self {
            No::Empty => Key::ScanEmpty,
            No::Long => Key::ScanLong,
            No::Grant => Key::FaultWhatPayloadRefused,
            No::Record => Key::ScanRecordBad,
            No::Http => Key::FaultWhatRemoteNotHttps,
            No::Id => Key::ScanNoSuchRecord,
            No::Consent => Key::ScanConsentElsewhere,
            No::Pay => Key::ScanPay,
            No::Other => Key::ScanOther,
            No::NotAddress => Key::ScanNotAddress,
            No::NotAddressOrKey => Key::ScanNotAddressOrKey,
            No::NotGrant => Key::ScanNotGrant,
            No::NotConsent => Key::ScanNotConsent,
        }
    }
}

fn starts(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len()).is_some_and(|x| x.eq_ignore_ascii_case(prefix))
}

fn hex(text: &str, digits: usize) -> bool {
    text.strip_prefix("0x").is_some_and(|x| x.len() == digits && x.bytes().all(|b| b.is_ascii_hexdigit()))
}

pub fn mine(shell: &Shell, address: &str) -> bool {
    let Some((row, _)) = shell.seated() else { return false };
    row.seats().into_iter().flat_map(|seat| [row.address(seat), row.current(seat)]).flatten().any(|a| a.hex().eq_ignore_ascii_case(address))
}

fn entry(shell: &Shell, id: &str) -> Result<Seen, No> {
    let (Some((rows, _)), Some(held)) = (shell.rows.as_ref(), shell.held.as_ref()) else { return Ok(Seen::Reading) };
    let same = |x: &str| x.eq_ignore_ascii_case(id);
    let named = |r: &&crate::ledgerx::Row| same(&r.id) || r.work.as_deref().is_some_and(same) || r.tx.as_ref().is_some_and(|(_, tx)| same(tx));
    let found = rows.iter().rev().find(|r| same(&r.id)).or_else(|| rows.iter().rev().find(named));
    if let Some(r) = found {
        let page = if r.kind == zikaron_glue::book::Kind::History { "works" } else { "ledger" };
        return Ok(Seen::Entry { page, id: r.id.clone() });
    }
    held.iter().find(|h| same(&h.id)).map(|h| Seen::Entry { page: "held", id: h.id.clone() }).ok_or(No::Id)
}

fn any(shell: &Shell, text: &str) -> Result<Seen, No> {
    if starts(text, zikaron_kit::tokens::BADGE_PREFIX) {
        return crate::payloadx::code_of(text).map(|code| Seen::Grant { code }).map_err(|_| No::Grant);
    }
    if starts(text, zikaron_glue::recordcode::PREFIX) {
        let code: String = text.split_whitespace().collect();
        return zikaron_glue::recordcode::decode(&code).map(|_| Seen::Record { code }).map_err(|_| No::Record);
    }
    if starts(text, "https://") {
        let base = crate::fetchx::base_of(text).map_err(|_| No::Http)?;
        let to = crate::chainx::https(base.as_str()).ok_or(No::Http)?;
        let (host, port, _) = to.parts();
        let host = if port == 443 { host.to_string() } else { format!("{host}:{port}") };
        return Ok(Seen::Url { base: base.as_str().to_string(), host });
    }
    if starts(text, "http://") {
        return Err(No::Http);
    }
    if !not_address(text, Takes::OrMarker) {
        let bare = text.strip_prefix(zikaron_glue::face::MARKER_PREFIX).unwrap_or(text);
        let hex = Address::parse(bare).map(|a| a.hex()).ok_or(No::Other)?;
        return Ok(Seen::Address { mine: mine(shell, &hex), hex });
    }
    if hex(text, 64) {
        return entry(shell, text);
    }
    if text.starts_with(zikaron_glue::face::CONSENT_PREFIX) {
        return Err(No::Consent);
    }
    Err(if starts(text, "ethereum:") { No::Pay } else { No::Other })
}

pub fn see(shell: &Shell, text: &str, want: Want) -> Result<Seen, No> {
    let text = text.trim();
    if text.is_empty() {
        return Err(No::Empty);
    }
    if text.len() > CAP {
        return Err(No::Long);
    }
    let address = |no: No| match any(shell, text) {
        Ok(a @ Seen::Address { .. }) => Ok(a),
        _ => Err(no),
    };
    match want {
        Want::Any => any(shell, text),
        Want::Address => address(No::NotAddress),
        Want::AddressOrKey => match crate::addressedx::key_of(text) {
            Some(_) => Ok(Seen::Key { hex: text.to_string() }),
            None => address(No::NotAddressOrKey),
        },
        Want::Grant if starts(text, zikaron_kit::tokens::BADGE_PREFIX) => any(shell, text),
        Want::Grant => Err(No::NotGrant),
        Want::Consent if text.starts_with(zikaron_glue::face::CONSENT_PREFIX) => Ok(Seen::Consent { text: text.to_string() }),
        Want::Consent => Err(No::NotConsent),
    }
}

pub fn read_first(shell: &mut Shell) {
    for a in [Action::ReadLedger, Action::ListHeld] {
        let there = if a == Action::ListHeld { shell.held.is_some() } else { shell.rows.is_some() };
        if !there {
            if let Applied::Trouble(f) = crate::action::apply(shell, a) {
                shell.faults.push(f);
            }
        }
    }
}

pub fn out(got: &Result<Seen, No>) -> Value {
    let kind = |k: &str| ("kind", s(k));
    match got {
        Ok(Seen::Grant { code }) => obj(vec![kind("grant"), ("code", s(code))]),
        Ok(Seen::Record { code }) => obj(vec![kind("record"), ("code", s(code))]),
        Ok(Seen::Url { base, host }) => obj(vec![kind("url"), ("url", s(base)), ("host", s(host))]),
        Ok(Seen::Address { hex, mine }) => obj(vec![kind("address"), ("address", s(hex)), ("mine", b(*mine))]),
        Ok(Seen::Entry { page, id }) => obj(vec![kind("entry"), ("page", s(*page)), ("id", s(id))]),
        Ok(Seen::Consent { text }) => obj(vec![kind("consent"), ("consent", s(text))]),
        Ok(Seen::Key { hex }) => obj(vec![kind("key"), ("key", s(hex))]),
        Ok(Seen::Reading) => obj(vec![kind("reading")]),
        Err(no) => obj(vec![kind("no"), ("why", s(format!("{no:?}"))), ("said", s(t(no.key())))]),
    }
}

pub fn qr_trouble(text: &str) -> Option<&'static str> {
    crate::qr::make(text.as_bytes()).err().map(|e| {
        t(match e {
            crate::qr::NotMade::TooLong => Key::Tail088,
            crate::qr::NotMade::SelfCheck => Key::Tail237,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHO: &str = "0xae3fce939c8260300d59b3036767f7391ce4ef06";

    fn shell() -> Shell {
        Shell::boot(zikaron_ui::skin::Dressed { found: zikaron_ui::fonts::Found::none(), missing: Vec::new() })
    }

    #[test]
    fn each_kind_of_text_is_told_by_its_own_name() {
        let sh = shell();
        let of = |x: &str| see(&sh, x, Want::Any);
        let id = format!("0x{}", "ab".repeat(32));
        assert_eq!(of(" \n"), Err(No::Empty));
        assert_eq!(of(&"a".repeat(CAP + 1)), Err(No::Long));
        assert_eq!(of("zikaron-grant:abc"), Err(No::Grant));
        assert_eq!(of("ZIKARON-GRANT:abc"), Err(No::Grant));
        assert_eq!(of("zikaron-record:abc"), Err(No::Record));
        assert_eq!(of("https://records.example/zikaron"), Ok(Seen::Url { base: "https://records.example/zikaron/".into(), host: "records.example".into() }));
        assert!(matches!(of("https://records.example:8443/a/"), Ok(Seen::Url { host, .. }) if host == "records.example:8443"));
        assert_eq!(of("https://records.example@kits-mirror.example/zikaron/"), Err(No::Http), "victim: one who reads the name before the @ and lands on the host after it");
        assert_eq!(of("http://records.example/"), Err(No::Http));
        assert_eq!(of(WHO), Ok(Seen::Address { hex: WHO.into(), mine: false }));
        assert_eq!(of(&format!("zikaron:{WHO}")), Ok(Seen::Address { hex: WHO.into(), mine: false }));
        assert_eq!(of(&id), Ok(Seen::Reading), "victim: one told the phone has no such record before its records were read");
        assert_eq!(of("zikaron-consent:abc"), Err(No::Consent));
        assert_eq!(of(&format!("ethereum:{WHO}@1")), Err(No::Pay));
        assert_eq!(of("WIFI:T:WPA;S:Cafe;P:latte;;"), Err(No::Other));
        assert_eq!(of("/etc/hosts"), Err(No::Other));
    }

    #[test]
    fn an_address_is_mine_only_for_the_identity_in_use() {
        let mut sh = shell();
        let row = |a: u8| {
            let addr = Address([a; 20]);
            crate::identity::Row {
                id: addr.hex(),
                keys: crate::identity::Keys::One { seat: crate::roles::Role::Author, addr },
                author_office: None,
                grantee_office: None,
                author_home: String::new(),
                grantee_home: String::new(),
                backed_words: false,
                backed_file: false,
                backup_at: String::new(),
                label: String::new(),
                created: String::new(),
                network: None,
                unread_network: None,
                reroot_of: None,
                last_seat: None,
            }
        };
        let (one, other) = (row(0x11).id, row(0x22).id);
        sh.seat_identities(Some(crate::identity::Registry { current: Some((one.clone(), crate::roles::Role::Author)), rows: vec![row(0x11), row(0x22)], left: Vec::new() }));
        let mine = |sh: &Shell, who: &str| matches!(see(sh, who, Want::Any), Ok(Seen::Address { mine: true, .. }));
        assert!(mine(&sh, &one));
        assert!(!mine(&sh, &other), "victim: one who scans another of their identities and is shown the ledger of the one in use as if it were that one's");
    }

    #[test]
    fn a_number_is_looked_for_among_what_was_read_and_said_missing_only_then() {
        let mut sh = shell();
        (sh.rows, sh.held) = (Some((Vec::new(), 0)), Some(Vec::new()));
        assert_eq!(see(&sh, &format!("0x{}", "ab".repeat(32)), Want::Any), Err(No::Id));
    }

    #[test]
    fn a_cell_takes_only_its_own_kind() {
        let sh = shell();
        let key = format!("0x02{}", "79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798");
        assert_eq!(see(&sh, "https://records.example/", Want::Address), Err(No::NotAddress));
        assert_eq!(see(&sh, &format!("ethereum:{WHO}@1"), Want::Address), Err(No::NotAddress), "victim: a grant made out to an address read off a payment code");
        assert!(matches!(see(&sh, WHO, Want::Address), Ok(Seen::Address { .. })));
        assert_eq!(see(&sh, &key, Want::AddressOrKey), Ok(Seen::Key { hex: key.clone() }));
        assert_eq!(see(&sh, &key, Want::Address), Err(No::NotAddress));
        assert!(matches!(see(&sh, WHO, Want::AddressOrKey), Ok(Seen::Address { .. })));
        assert_eq!(see(&sh, "zikaron-record:abc", Want::AddressOrKey), Err(No::NotAddressOrKey));
        assert_eq!(see(&sh, WHO, Want::Grant), Err(No::NotGrant));
        assert_eq!(see(&sh, "zikaron-grant:abc", Want::Grant), Err(No::Grant));
        assert_eq!(see(&sh, WHO, Want::Consent), Err(No::NotConsent));
        assert_eq!(see(&sh, "zikaron-consent:abc", Want::Consent), Ok(Seen::Consent { text: "zikaron-consent:abc".into() }));
    }

    #[test]
    fn a_code_too_long_says_so() {
        assert_eq!(qr_trouble(&"a".repeat(CAP)), None);
        assert_eq!(qr_trouble(&"a".repeat(CAP + 1)), Some(t(Key::Tail088)), "victim: one holding out a blank square");
        assert_eq!(crate::qr::capacity(40), CAP);
        assert_eq!(zikaron_glue::recordcode::CAP, CAP);
    }

    #[test]
    fn no_refusal_repeats_what_was_scanned() {
        let sh = shell();
        for x in ["zikaron-grant:SECRETSECRET", "zikaron-record:SECRETSECRET", "http://SECRETSECRET/", "SECRETSECRET"] {
            let got = zikaron::json::canon_bytes(&out(&see(&sh, x, Want::Any)));
            assert!(!String::from_utf8_lossy(&got).contains("SECRETSECRET"), "{x}");
        }
    }
}
