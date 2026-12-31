use app::action::{apply_settled, Action, Applied};
use app::window::Walk;
use std::path::PathBuf;
use zikaron_ui::egui;

fn base(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zk-grant-links-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("a scratch folder");
    d
}

fn short(id: &str) -> String {
    format!("{}\u{2026}{}", &id[..6], &id[id.len() - 4..])
}

fn rows(shell: &app::shell::Shell) -> Vec<app::grantx::Row> {
    app::grantx::table(shell.home.as_ref().expect("a home")).expect("the grants")
}

fn walk(shell: app::shell::Shell, steps: &[Walk]) -> (app::shell::Shell, Vec<Vec<String>>) {
    let ctx = egui::Context::default();
    let _ = zikaron_ui::skin::dress(&ctx);
    let place = app::nav::Place::View(app::nav::View::Grants, app::nav::tab::GRANTS_LIST);
    let mut all = vec![Walk::Land(app::task::Kind::Grants), Walk::Land(app::task::Kind::Ledger)];
    all.extend_from_slice(steps);
    let (shell, mut said) = app::window::probe_walk(&ctx, shell, place, None, &all, 1180.0, 900.0);
    said.remove(0);
    (shell, said)
}

fn migrated(tag: &str) -> (app::shell::Shell, app::grantx::Row, app::grantx::Row, PathBuf) {
    let at = base(tag);
    let (mut a, old, _, _) = super::grant_packages::author(&at, "迁移的那一件");
    let v = super::venue::venue();
    super::venue::in_venue(&mut a, &v);
    let before = rows(&a);
    let old_before = before.iter().find(|r| r.id.eq_ignore_ascii_case(&old)).expect("the old grant").clone();
    match apply_settled(&mut a, Action::MigrateGrants) {
        Applied::GrantsMigrated { count: 1, .. } => {}
        other => panic!("migrated: {other:?}"),
    }
    let after = rows(&a);
    let old_row = after.iter().find(|r| r.id.eq_ignore_ascii_case(&old)).expect("the old grant still there").clone();
    let new_row = after.iter().find(|r| r.member).expect("the new grant").clone();
    let now = a.chain_now();
    assert_eq!(old_row.badge(now), old_before.badge(now), "the old grant's badge does not move");
    (a, old_row, new_row, at)
}

fn says(texts: &[String], seq: u64, id: &str) -> bool {
    texts.iter().any(|x| x.contains(&format!("#{seq}")) && x.contains(&short(id)))
}

fn names_in_row(texts: &[String], seq: u64) -> bool {
    let no = format!("#{seq}");
    texts.iter().any(|x| x.contains(&no) && *x != no)
}

#[test]
fn after_a_migration_each_grant_names_the_other_in_the_list_the_details_and_the_revoke_sheet() {
    if super::alone_in(module_path!(), "after_a_migration_each_grant_names_the_other_in_the_list_the_details_and_the_revoke_sheet") {
        return;
    }
    let (a, old, new, at) = migrated("pair");
    let (a, said) = walk(a, &[]);
    let list = &said[0];
    assert!(names_in_row(list, old.seq), "the list names #{} beside the new grant: {list:?}", old.seq);
    assert!(names_in_row(list, new.seq), "the list names #{} beside the old grant: {list:?}", new.seq);
    let revoke = app::lang::t(app::lang::Key::PageRevoke).to_string();
    let (a, said) = walk(a, &[Walk::Press(format!("#{}", new.seq)), Walk::Press(revoke.clone())]);
    assert!(says(&said[1], old.seq, &old.id), "the new grant's details name the one it replaces: {:?}", said[1]);
    assert!(said[2].iter().any(|x| x.contains(&format!("#{}", old.seq))), "the revoke sheet of the new grant names #{}: {:?}", old.seq, said[2]);
    let (_, said) = walk(a, &[Walk::Press(format!("#{}", old.seq)), Walk::Press(revoke)]);
    assert!(says(&said[1], new.seq, &new.id), "the old grant's details name the one replacing it: {:?}", said[1]);
    assert!(said[2].iter().any(|x| x.contains(&format!("#{}", new.seq))), "the revoke sheet of the old grant names #{}: {:?}", new.seq, said[2]);
    let _ = std::fs::remove_dir_all(&at);
}

fn t(k: app::lang::Key) -> String {
    app::lang::t(k).to_string()
}

fn no_link_words(texts: &[String]) -> bool {
    use app::lang::Key as K;
    let heads: Vec<String> = [K::GrantReplacesNo, K::GrantReplacedByNo, K::RevokeAlsoReplaced, K::RevokeAlsoReplacing, K::StoryAlsoReplaced, K::StoryAlsoReplacing].iter().map(|k| app::lang::t(*k).split("{0}").next().unwrap_or_default().to_string()).filter(|h| !h.is_empty()).collect();
    !texts.iter().any(|x| *x == t(K::GrantReplaces) || *x == t(K::GrantReplacedBy) || heads.iter().any(|h| x.starts_with(h.as_str())))
}

#[test]
fn a_grant_never_migrated_has_no_link_and_draws_no_more_words() {
    if super::alone_in(module_path!(), "a_grant_never_migrated_has_no_link_and_draws_no_more_words") {
        return;
    }
    let at = base("plain");
    let (a, grant, _, _) = super::grant_packages::author(&at, "从没迁过的那一件");
    let row = rows(&a).into_iter().find(|r| r.id.eq_ignore_ascii_case(&grant)).expect("the grant");
    assert_eq!((row.supersedes.as_deref(), row.superseded_by.as_deref()), (None, None), "both cells empty");
    let (_, said) = walk(a, &[Walk::Press(format!("#{}", row.seq)), Walk::Press(t(app::lang::Key::PageRevoke))]);
    for (i, texts) in said.iter().enumerate() {
        assert!(no_link_words(texts), "step {i}: no link words: {texts:?}");
    }
    assert!(said[1].iter().any(|x| *x == t(app::lang::Key::U3TermsDoc)), "the details are up: {:?}", said[1]);
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn both_cells_and_the_words_of_a_migrated_pair_follow_the_revocation_pairing() {
    if super::alone_in(module_path!(), "both_cells_and_the_words_of_a_migrated_pair_follow_the_revocation_pairing") {
        return;
    }
    use app::lang::{fill1, Key as K};
    let (a, old, new, at) = migrated("cells");
    assert_eq!((new.supersedes.as_deref(), new.superseded_by.as_deref()), (Some(old.id.as_str()), None), "the new grant replaces the old");
    assert_eq!((old.supersedes.as_deref(), old.superseded_by.as_deref()), (None, Some(new.id.as_str())), "the old grant is replaced by the new");
    assert!(!old.migratable(a.chain_now()), "a replaced grant is not offered again");
    let pile = a.home.as_ref().expect("a home").ledger().expect("a ledger").pile().expect("entries").items;
    for (row, other) in [(&new, &old), (&old, &new)] {
        let pair = zikaron_send::withdraw::pair(&pile, &row.id).expect("a pair");
        let ids = [zikaron::hexfmt::encode(&zikaron::cryptox::sha256(&pair.grant)), pair.old.clone().unwrap_or_default()];
        assert!(ids.contains(&row.id) && ids.contains(&other.id), "the window's two is the pair revoking reads: {ids:?}");
    }
    let (a, said) = walk(a, &[]);
    assert!(said[0].contains(&fill1(K::GrantReplacesNo, &format!("#{}", old.seq))), "{:?}", said[0]);
    assert!(said[0].contains(&fill1(K::GrantReplacedByNo, &format!("#{}", new.seq))), "{:?}", said[0]);
    assert_eq!(said[0].iter().filter(|x| **x == t(K::BadgeLive) || **x == t(K::BadgeUnknown)).count(), 2, "both still stand by their own badge: {:?}", said[0]);
    let (a, said) = walk(a, &[Walk::Press(format!("#{}", new.seq)), Walk::Press(t(K::PageRevoke))]);
    assert!(said[1].contains(&t(K::GrantReplaces)) && said[1].contains(&format!("#{} \u{b7} {}", old.seq, short(&old.id))), "{:?}", said[1]);
    assert!(said[2].contains(&fill1(K::RevokeAlsoReplaced, &format!("#{}", old.seq))), "{:?}", said[2]);
    let (a, said) = walk(a, &[Walk::Press(format!("#{}", new.seq)), Walk::Press(t(K::GrantReplaces))]);
    assert!(said[2].contains(&format!("#{} \u{b7} {}", new.seq, short(&new.id))) && said[2].contains(&t(K::GrantReplacedBy)), "pressed through to the old grant: {:?}", said[2]);
    let (_, said) = walk(a, &[Walk::Press(format!("#{}", old.seq)), Walk::Press(t(K::PageRevoke))]);
    assert!(said[2].contains(&fill1(K::RevokeAlsoReplacing, &format!("#{}", new.seq))), "{:?}", said[2]);
    let _ = std::fs::remove_dir_all(&at);
}

fn land_member_grant(shell: &mut app::shell::Shell, supersedes: &str) -> String {
    use zikaron::json::Value;
    let home = shell.home.as_ref().expect("the author's home");
    let (seq, prev) = app::ledgerx::head(home).expect("a head").expect("a ledger with a head");
    let me = shell.anchor.expect("the seat's key in office");
    let secret = [Some(app::places::key_slot(&me)), app::register::account_now().ok().flatten()]
        .into_iter()
        .flatten()
        .filter_map(|slot| app::key::load(Some(&slot)).ok().flatten())
        .find(|k| k.address() == Some(me))
        .expect("the seat's key");
    let root = app::auditx::root_of(&home.ledger().expect("a ledger").pile().expect("entries").items).expect("its root");
    let venue = zikaron_anchor::revoke::venue(super::venue::CHAIN).expect("the venue");
    let body = Value::Obj(vec![
        ("grantee".to_string(), Value::Str(format!("0x{}", "35".repeat(20)))),
        ("ledger".to_string(), Value::Str(root)),
        ("revocation".to_string(), Value::Obj(vec![("at".to_string(), Value::Str(zikaron::hexfmt::encode(&venue.contract))), ("chain".to_string(), Value::Int(super::venue::CHAIN))])),
        ("supersedes".to_string(), Value::Str(supersedes.to_string())),
        ("terms".to_string(), Value::Str(format!("0x{}", "45".repeat(32)))),
        ("work".to_string(), Value::Str(format!("0x{}", "6f".repeat(32)))),
    ]);
    let e = app::entryx::seal_under(zikaron_glue::book::Law::Two, &secret, zikaron_glue::book::Kind::Grant.as_str(), seq + 1, Some(&prev), body).expect("sealed");
    let name = zikaron_store::EntryName::parse(e.id.trim_start_matches("0x")).expect("an entry name");
    home.ledger().expect("a ledger").append(&name, &e.bytes).expect("landed");
    shell.stale_rows();
    shell.stale_grants();
    e.id
}

#[test]
fn a_grant_that_replaces_one_not_in_this_ledger_names_it_by_short_id_alone() {
    if super::alone_in(module_path!(), "a_grant_that_replaces_one_not_in_this_ledger_names_it_by_short_id_alone") {
        return;
    }
    use app::lang::{fill1, Key as K};
    let at = base("absent");
    let (mut a, _, _, _) = super::grant_packages::author(&at, "替代账外一份的那一件");
    let absent = format!("0x{}", "77".repeat(32));
    let id = land_member_grant(&mut a, &absent);
    let row = rows(&a).into_iter().find(|r| r.id.eq_ignore_ascii_case(&id)).expect("the grant");
    assert_eq!(row.supersedes.as_deref(), Some(absent.as_str()));
    let (_, said) = walk(a, &[Walk::Press(format!("#{}", row.seq)), Walk::Press(t(K::PageRevoke))]);
    assert!(said[0].contains(&fill1(K::GrantReplacesNo, &short(&absent))), "the list: the short ID: {:?}", said[0]);
    assert!(said[1].contains(&short(&absent)) && !said[1].iter().any(|x| x.contains('#') && x.contains(&short(&absent))), "the details: the short ID and no number: {:?}", said[1]);
    assert!(!said[2].iter().any(|x| x.starts_with(app::lang::t(K::RevokeAlsoReplaced).split("{0}").next().unwrap_or_default())), "no grant here to revoke with it: {:?}", said[2]);
    let _ = std::fs::remove_dir_all(&at);
}

#[test]
fn revoking_either_grant_of_a_migrated_pair_revokes_both_and_each_history_says_so() {
    if super::alone_in(module_path!(), "revoking_either_grant_of_a_migrated_pair_revokes_both_and_each_history_says_so") {
        return;
    }
    use app::lang::{fill1, Key as K};
    for (tag, newer) in [("revoke-new", true), ("revoke-old", false)] {
        let (mut a, old, new, at) = migrated(tag);
        let (pick, other) = if newer { (&new, &old) } else { (&old, &new) };
        match apply_settled(&mut a, Action::Revoke { grant: pick.id.clone(), case: String::new() }) {
            Applied::Revoked { notice: Some(n), .. } => assert!(n.withdrawn, "{tag}: withdrawn: {n:?}"),
            other => panic!("{tag}: revoked: {other:?}"),
        }
        let now = a.chain_now();
        let after = rows(&a);
        for id in [&old.id, &new.id] {
            let r = after.iter().find(|r| r.id.eq_ignore_ascii_case(id)).expect("still listed");
            assert_eq!(r.badge(now), app::grantx::Badge::Revoked, "{tag}: both revoked");
        }
        let (pick_key, other_key) = if newer { (K::StoryAlsoReplaced, K::StoryAlsoReplacing) } else { (K::StoryAlsoReplacing, K::StoryAlsoReplaced) };
        let (a, said) = walk(a, &[Walk::Press(format!("#{}", pick.seq)), Walk::Press(t(K::DoReadStory))]);
        assert!(said[2].iter().any(|x| x.contains(&fill1(pick_key, &format!("#{}", other.seq)))), "{tag}: the history of the one revoked: {:?}", said[2]);
        let (_, said) = walk(a, &[Walk::Press(format!("#{}", other.seq)), Walk::Press(t(K::DoReadStory))]);
        assert!(said[2].iter().any(|x| x.contains(&fill1(other_key, &format!("#{}", pick.seq)))), "{tag}: the history of the other: {:?}", said[2]);
        let _ = std::fs::remove_dir_all(&at);
    }
}
