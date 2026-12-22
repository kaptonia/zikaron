use app::roles::Role;
use zikaron::json::Value;

fn text(v: &Value, k: &str) -> String {
    v.member(k).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

fn utf8(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).expect("text")
}

fn generations(role: Role) -> String {
    let family = |g: u32| -> Option<String> {
        let text = app::family::path_text_at(role, g);
        let mut segs: Vec<String> = text.split('/').map(str::to_string).collect();
        (segs.get(4).map(String::as_str) == Some(g.to_string().as_str())).then(|| {
            segs[4] = "g".into();
            segs.join("/")
        })
    };
    let first = family(0);
    if (1..=app::family::GROUPS_SEARCHED).all(|g| family(g) == first) {
        first.unwrap_or_default()
    } else {
        String::new()
    }
}

fn source_of(rel: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn quoted(rest: &str) -> Option<String> {
    let rest = rest.trim();
    let (raw, body) = match rest.strip_prefix('r') {
        Some(r) => (true, r.strip_prefix('"')?),
        None => (false, rest.strip_prefix('"')?),
    };
    let end = body.find('"')?;
    let text = &body[..end];
    Some(if raw { text.to_string() } else { text.replace("\\\\", "\\") })
}

fn written(rel: &str, name: &str) -> String {
    source_of(rel)
        .lines()
        .find_map(|l| {
            let l = l.trim();
            l.strip_prefix(&format!("{name}: ")).or_else(|| l.strip_prefix(&format!("pub const {name}: &str = "))).and_then(quoted)
        })
        .unwrap_or_else(|| panic!("{rel}: no {name}"))
}

const PACK_OWN: &str = "crates/zikaron-pack/src/own.rs";

fn places() -> Vec<(&'static str, String)> {
    vec![
        ("zikaron_pack::own::WINDOWS.product", written(PACK_OWN, "product")),
        ("zikaron_pack::own::WINDOWS.upgrade", written(PACK_OWN, "upgrade")),
        ("zikaron_pack::own::WINDOWS.menu_id", written(PACK_OWN, "menu_id")),
        ("zikaron_pack::own::WINDOWS.desktop_id", written(PACK_OWN, "desktop_id")),
        ("zikaron_pack::own::WINDOWS.machine_path_id", written(PACK_OWN, "machine_path_id")),
        ("zikaron_pack::own::WINDOWS.user_path_id", written(PACK_OWN, "user_path_id")),
        ("zikaron_pack::own::WINDOWS.registry", written(PACK_OWN, "registry")),
        ("app::home::HOME_STEM", app::home::HOME_STEM.into()),
        ("app::backup::APP", app::backup::APP.into()),
        ("app::backup::EXT", app::backup::EXT.into()),
        ("app::mirror::STEM", app::mirror::STEM.into()),
        ("app::home::APP_DIR", app::home::APP_DIR.into()),
        ("app::update::DIR", app::update::DIR.into()),
        ("app::own::UPDATE_REPO", app::own::UPDATE_REPO.into()),
        ("zikaron_net::USER_AGENT", zikaron_net::USER_AGENT.into()),
        ("app::backup::MAGIC", utf8(app::backup::MAGIC)),
        ("zikaron_glue::sealed::MAGIC", utf8(zikaron_glue::sealed::MAGIC)),
        ("zikaron_glue::sealed::MAGIC_V2", utf8(zikaron_glue::sealed::MAGIC_V2)),
        ("app::local::GONE", utf8(app::local::GONE)),
        ("zikaron_glue::container::MAGIC", zikaron_glue::container::MAGIC.into()),
        ("zikaron_glue::addressed::MAGIC", utf8(zikaron_glue::addressed::MAGIC)),
        ("app::keybox::SHAPE", app::keybox::SHAPE.into()),
        ("app::keybox::SHAPE_V2", app::keybox::SHAPE_V2.into()),
        ("app::keybox::SHAPE_V1", app::keybox::SHAPE_V1.into()),
        ("app::identity::SHAPE", app::identity::SHAPE.into()),
        ("app::identity::SHAPE_V1", app::identity::SHAPE_V1.into()),
        ("app::machine::SHAPE", app::machine::SHAPE.into()),
        ("app::update::FORM", app::update::FORM.into()),
        ("app::recordsx::FORM", app::recordsx::FORM.into()),
        ("app::backup::INDEX_FORM", app::backup::INDEX_FORM.into()),
        ("app::verifiedx::FORM", app::verifiedx::FORM.into()),
        ("app::checkedx::FORM", app::checkedx::FORM.into()),
        ("app::checkx::AUDIT_FORM", app::checkx::AUDIT_FORM.into()),
        ("zikaron_seal::readnets::FORM", zikaron_seal::readnets::FORM.into()),
        ("app::kitsindex::FORM", app::kitsindex::FORM.into()),
        ("zikaron_glue::anchorproofs::FORM", zikaron_glue::anchorproofs::FORM.into()),
        ("zikaron::tokens::SPEC", zikaron::tokens::SPEC.into()),
        ("zikaron::v2::tokens::SPEC", zikaron::v2::tokens::SPEC.into()),
        ("zikaron_kit::tokens::SPEC_FPM", zikaron_kit::tokens::SPEC_FPM.into()),
        ("zikaron_kit::tokens::SPEC_ACK", zikaron_kit::tokens::SPEC_ACK.into()),
        ("zikaron_kit::tokens::SPEC_KIT", zikaron_kit::tokens::SPEC_KIT.into()),
        ("zikaron_kit::v2::tokens::SPEC_KIT", zikaron_kit::v2::tokens::SPEC_KIT.into()),
        ("zikaron::tokens::Domain::Entry", zikaron::tokens::Domain::Entry.as_str().into()),
        ("zikaron::tokens::Domain::Adoption", zikaron::tokens::Domain::Adoption.as_str().into()),
        ("zikaron::v2::tokens::Domain::Entry", zikaron::v2::tokens::Domain::Entry.as_str().into()),
        ("zikaron_kit::tokens::BADGE_PREFIX", zikaron_kit::tokens::BADGE_PREFIX.into()),
        ("zikaron_glue::recording::FAMILY", zikaron_glue::recording::FAMILY.into()),
        ("app::keybox::LOCAL_INFO", utf8(app::keybox::LOCAL_INFO)),
        ("app::keybox::NAMES_INFO", utf8(app::keybox::NAMES_INFO)),
        ("app::keybox::BIND_DOMAIN", utf8(app::keybox::BIND_DOMAIN)),
        ("app::keybox::MEMBER_INFO", utf8(app::keybox::MEMBER_INFO)),
        ("app::local::OWNER_DOMAIN", app::local::OWNER_DOMAIN.into()),
        ("app::local::PLACE_DOMAIN", app::local::PLACE_DOMAIN.into()),
        ("app::local::PLACE_KEY_INFO", app::local::PLACE_KEY_INFO.into()),
        ("zikaron_glue::addressed::INFO", zikaron_glue::addressed::INFO.into()),
        ("zikaron_send::sent::SEAL_INFO", zikaron_send::sent::SEAL_INFO.into()),
        ("app::family::path_text(Author)", app::family::path_text(Role::Author)),
        ("app::family::path_text(Grantee)", app::family::path_text(Role::Grantee)),
        ("app::family::path_text_at(Author, g)", generations(Role::Author)),
        ("app::family::path_text_at(Grantee, g)", generations(Role::Grantee)),
        ("zikaron_anchor::book::row(11155111)", zikaron_anchor::book::row(11_155_111).unwrap_or_default()),
        ("zikaron_anchor::book::row(1)", zikaron_anchor::book::row(1).unwrap_or_default()),
        ("zikaron_anchor::book::row(42161)", zikaron_anchor::book::row(42_161).unwrap_or_default()),
        ("zikaron_anchor::book::row(10)", zikaron_anchor::book::row(10).unwrap_or_default()),
        ("zikaron_anchor::book::row(11155420)", zikaron_anchor::book::row(11_155_420).unwrap_or_default()),
        ("zikaron_anchor::book::CODE_HASH", zikaron_anchor::book::CODE_HASH.into()),
        ("zikaron_anchor::revoke::CODE_HASH", zikaron_anchor::revoke::CODE_HASH.into()),
        ("app::home::HOME_ENV", app::home::HOME_ENV.into()),
        ("zikaron_os::DATA_VAR", zikaron_os::DATA_VAR.into()),
        ("app::trace::SINK_ENV", app::trace::SINK_ENV.into()),
        ("app::own::ASKS_OUT", app::own::ASKS_OUT.into()),
        ("zikaron_net::LOOPBACK_ONLY_VAR", zikaron_net::LOOPBACK_ONLY_VAR.into()),
        ("app::chainx::REST_KEYS_ENV", app::chainx::REST_KEYS_ENV.into()),
        ("zikaron_os::door::NAME_HEAD", zikaron_os::door::NAME_HEAD.into()),
        ("zikaron_glue::door::FORM", zikaron_glue::door::FORM.into()),
        ("zikaron_os::cli_path::ENV_DIR", zikaron_os::cli_path::ENV_DIR.into()),
        ("zikaron_os::machine::POINTER", zikaron_os::machine::POINTER.into()),
        ("app::kitsindex::DIR/FILE", format!("{}/{}", app::kitsindex::DIR, app::kitsindex::FILE)),
        ("app::kitsindex::DIR/verifiedx::DIR", format!("{}/{}", app::kitsindex::DIR, app::verifiedx::DIR)),
        ("zikaron_glue::names::MANIFEST", zikaron_glue::names::MANIFEST.into()),
        ("zikaron_glue::container::EXT_KIT", zikaron_glue::container::EXT_KIT.into()),
        ("zikaron_glue::container::EXT_HAND", zikaron_glue::container::EXT_HAND.into()),
        ("zikaron_glue::names::HANDOFF_NOTE", zikaron_glue::names::HANDOFF_NOTE.into()),
        ("zikaron_seal::pens::FILE", zikaron_seal::pens::FILE.into()),
        ("zikaron_glue::face::ENTRY_TYPE", zikaron_glue::face::ENTRY_TYPE.into()),
        ("zikaron_glue::face::DOMAIN", zikaron_glue::face::DOMAIN.into()),
        ("zikaron_glue::face::MARKER_PREFIX", zikaron_glue::face::MARKER_PREFIX.into()),
        ("zikaron_glue::face::CONSENT_PREFIX", zikaron_glue::face::CONSENT_PREFIX.into()),
        ("zikaron_seal::places::CREDENTIAL_HEAD", zikaron_seal::places::CREDENTIAL_HEAD.into()),
        ("zikaron_seal::credential::DOMAIN", utf8(zikaron_seal::credential::DOMAIN)),
        ("zikaron_seal::credential::PASS_ENV", zikaron_seal::credential::PASS_ENV.into()),
        ("zikaron_seal::credential::PASS_PREFIX", zikaron_seal::credential::PASS_PREFIX.into()),
    ]
}

#[test]
fn the_register_is_the_codes_literals_both_ways() {
    let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("family-literals.json")).expect("the register");
    let reg = zikaron::json::parse(&bytes).expect("the register reads");
    assert_eq!(text(&reg, "schema"), "zikaron-family-literals/1");
    assert!(reg.member("foreign").map(|f| matches!(f, Value::Obj(m) if m.is_empty())).unwrap_or(false), "foreign is an empty object");
    let roles: Vec<String> = reg.member("roles").and_then(|r| r.as_arr()).expect("roles").iter().filter_map(|r| r.as_str().map(str::to_string)).collect();
    let entries = reg.member("entries").and_then(|e| e.as_arr()).expect("entries").clone();
    let places = places();
    for e in &entries {
        let (role, literal, at) = (text(e, "role"), text(e, "literal"), text(e, "at"));
        assert!(roles.contains(&role), "{at}: role {role} is not in the register's list");
        assert!(!text(e, "says").is_empty(), "{at}: says what it is");
        let value = places.iter().find(|(p, _)| *p == at).map(|(_, v)| v.clone()).unwrap_or_else(|| panic!("{at}: no such place in the code"));
        assert_eq!(literal, value, "{at}: the register and the code differ");
    }
    for (at, _) in &places {
        assert!(entries.iter().any(|e| text(e, "at") == *at), "{at}: a family literal with no entry");
    }
    literals_within_register(&reg);
}

fn literals_within_register(reg: &Value) {
    let entries = reg.member("entries").and_then(|e| e.as_arr()).expect("entries").clone();
    let mut seen: Vec<(String, String)> = Vec::new();
    for e in &entries {
        let (role, literal) = (text(e, "role"), text(e, "literal"));
        assert!(!seen.contains(&(role.clone(), literal.clone())), "{literal:?} twice in role {role}");
        seen.push((role, literal));
    }
    let pairs: Vec<(String, Vec<String>)> = reg
        .member("pairs")
        .and_then(|p| p.as_arr())
        .expect("pairs")
        .iter()
        .map(|p| (text(p, "literal"), p.member("roles").and_then(|r| r.as_arr()).map(|r| r.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()))
        .collect();
    for (_, literal) in &seen {
        let mut in_roles: Vec<String> = seen.iter().filter(|(_, l)| l == literal).map(|(r, _)| r.clone()).collect();
        in_roles.sort();
        if in_roles.len() > 1 {
            let listed = pairs.iter().any(|(l, rs)| {
                let mut rs = rs.clone();
                rs.sort();
                l == literal && rs == in_roles
            });
            assert!(listed, "{literal:?} is in {in_roles:?} without a listed pair");
        }
    }
    for (literal, rs) in &pairs {
        assert!(rs.len() == 2 && rs.iter().all(|r| seen.contains(&(r.clone(), literal.clone()))), "the pair {literal:?} is a literal in exactly those two roles");
    }
}

fn refused(register: &[u8]) -> Option<String> {
    let reg = zikaron::json::parse(register).expect("a small register reads");
    let r = std::panic::catch_unwind(|| literals_within_register(&reg));
    r.err().map(|p| p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())
}

#[test]
fn a_register_with_a_literal_twice_in_one_role_is_refused() {
    let dup = br#"{"entries":[{"role":"magic","literal":"ZK1"},{"role":"magic","literal":"ZK1"}],"pairs":[]}"#;
    let said = refused(dup).expect("refused");
    assert!(said.contains("twice in role magic"), "{said}");
    let apart = br#"{"entries":[{"role":"magic","literal":"ZK1"},{"role":"magic","literal":"ZK2"}],"pairs":[]}"#;
    assert_eq!(refused(apart), None, "two literals in one role pass");
}

#[test]
fn a_register_with_a_cross_role_literal_and_no_pair_is_refused() {
    let unpaired = br#"{"entries":[{"role":"magic","literal":"ZK1"},{"role":"form","literal":"ZK1"}],"pairs":[]}"#;
    let said = refused(unpaired).expect("refused");
    assert!(said.contains("without a listed pair"), "{said}");
    let paired = br#"{"entries":[{"role":"magic","literal":"ZK1"},{"role":"form","literal":"ZK1"}],"pairs":[{"literal":"ZK1","roles":["form","magic"]}]}"#;
    assert_eq!(refused(paired), None, "listed as a pair, it passes");
}

#[test]
fn the_installers_names_are_this_products_and_its_definition_names_none() {
    let bytes = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("family-literals.json")).expect("the register");
    let reg = zikaron::json::parse(&bytes).expect("the register reads");
    let literals: Vec<String> = reg.member("entries").and_then(|e| e.as_arr()).expect("entries").iter().map(|e| text(e, "literal")).collect();
    for field in ["product", "folder", "menu", "registry", "upgrade", "menu_id", "desktop_id", "machine_path_id", "user_path_id"] {
        let v = written(PACK_OWN, field);
        assert!(literals.contains(&v), "{field} {v:?}: each name the installer gives this product is in the register");
    }
    let platform = "crates/zikaron-os/src/own.rs";
    assert_eq!(written(platform, "INSTALL_RECORD"), written(PACK_OWN, "registry"), "the switch and the update check read the key the installer writes");
    assert_eq!(written(platform, "RECORD_VALUE"), written("crates/zikaron-pack/src/windows.rs", "RECORD_VALUE"), "and the value under it");
    let definition = source_of("packaging/windows/installer.wxs");
    let mut bare = String::new();
    let mut rest = definition.as_str();
    while let Some(at) = rest.find("$(var.") {
        bare.push_str(&rest[..at]);
        rest = rest[at..].find(')').map(|e| &rest[at + e + 1..]).unwrap_or("");
    }
    bare.push_str(rest);
    let lower = bare.to_lowercase();
    for v in ["product", "publisher", "folder", "registry", "upgrade", "menu_id", "desktop_id", "machine_path_id", "user_path_id", "url", "window_exe", "cli_exe"] {
        let named = written(PACK_OWN, v).to_lowercase();
        assert!(!lower.contains(&named), "the definition spells {v} {named:?}: every value is handed in");
    }
    let guid = bare.split(|c: char| !(c.is_ascii_hexdigit() || c == '-')).any(|w| {
        let parts: Vec<usize> = w.split('-').map(str::len).collect();
        parts == [8, 4, 4, 4, 12]
    });
    assert!(!guid, "no identity is written in the definition");
    assert!(!definition.contains("<!--"), "the definition carries no comments");
}
