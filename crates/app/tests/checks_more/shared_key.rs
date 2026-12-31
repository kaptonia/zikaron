use app::action::{apply_settled, Action, Applied, ImportForm};
use app::fault::Known;
use app::key::{Address, Secret};
use app::roles::Role;
use app::shell::Shell;

const PRIMARY: &str = "letter advice cage absurd amount doctor acoustic avoid letter advice cage above";
const WORDS: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
const KEY: [u8; 32] = [7; 32];
const PW: &str = "a long key file password";

fn import(shell: &mut Shell, form: ImportForm, label: &str) -> String {
    let got = apply_settled(shell, Action::ImportIdentity { form, seat: Role::Author, label: label.into(), network: app::deploy::CUSTOM.into() });
    assert!(!matches!(got, Applied::Trouble(_)), "{label}: {got:?}");
    app::register::view().expect("the register").rows.iter().find(|r| r.label == label).expect("listed").id.clone()
}

fn address() -> Address {
    Secret::take(KEY).and_then(|k| k.address()).expect("an address")
}

fn slot() -> Option<Vec<u8>> {
    app::keybox::get(&app::places::key_slot(&address())).expect("the vault reads")
}

fn handed_to_the_key(held_by_another: bool) -> (Shell, Option<String>, String) {
    super::vault_open();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&zikaron_ui::egui::Context::default()));
    import(&mut shell, ImportForm::Words(PRIMARY.into()), "primary");
    let other = held_by_another.then(|| import(&mut shell, ImportForm::PrivateKey { key: format!("0x{}", "07".repeat(32)).into(), keyfile: None }, "other"));
    if !held_by_another {
        app::keybox::put(&app::places::key_slot(&address()), &KEY).expect("the key in the vault");
    }
    let id = import(&mut shell, ImportForm::Words(WORDS.into()), "handed");
    shell.seat_identities(Some(app::register::view().expect("the register")));
    assert!(app::action::follow_office(&mut shell, Some(&(address().hex(), 1, true))), "the ledger was handed to that key and the seat follows it");
    let row = app::register::view().expect("the register").find(&id).cloned().expect("listed");
    assert_eq!(row.current(Role::Author), Some(address()));
    (shell, other, id)
}

fn deleted(id: &str) -> Result<(), Option<Known>> {
    app::register::change(|reg| app::identity::delete(reg, id, false)).map(|_| ()).map_err(|f| f.which())
}

#[test]
fn deleting_an_identity_leaves_the_key_another_identity_stands_on() {
    if super::alone_in(module_path!(), "deleting_an_identity_leaves_the_key_another_identity_stands_on") {
        return;
    }
    let (_shell, other, id) = handed_to_the_key(true);
    assert_eq!(deleted(&id), Ok(()));
    assert_eq!(slot().as_deref(), Some(&KEY[..]), "victim: one who handed a ledger to their other identity here and then deleted the first: the other's only key is gone");
    let other = other.expect("the other");
    app::register::change(|reg| app::identity::mark(reg, &other, false, true, None)).expect("a key file on record");
    assert_eq!(deleted(&other), Ok(()));
    assert_eq!(slot(), None, "the last one standing on it takes it along");
}

#[test]
fn deleting_the_keys_own_identity_leaves_it_to_the_one_that_follows() {
    if super::alone_in(module_path!(), "deleting_the_keys_own_identity_leaves_it_to_the_one_that_follows") {
        return;
    }
    let (_shell, other, _id) = handed_to_the_key(true);
    let other = other.expect("the other");
    app::register::change(|reg| app::identity::mark(reg, &other, false, true, None)).expect("a key file on record");
    assert_eq!(deleted(&other), Ok(()));
    assert_eq!(slot().as_deref(), Some(&KEY[..]), "the seat that follows still signs with it");
}

#[test]
fn words_written_down_do_not_let_go_of_a_key_they_do_not_give() {
    if super::alone_in(module_path!(), "words_written_down_do_not_let_go_of_a_key_they_do_not_give") {
        return;
    }
    let (_shell, _, id) = handed_to_the_key(false);
    let row = |id: &str| app::register::view().expect("the register").find(id).cloned().expect("listed");
    assert!(row(&id).backed_words, "the words are on record as written down");
    assert_eq!(deleted(&id), Err(Some(Known::DeleteUnbacked)), "victim: one whose words are on paper and whose seat's key is not in them");
    assert!(slot().is_some(), "refused: nothing went");
    let dir = std::env::temp_dir().join(format!("zk-shared-key-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = |k: [u8; 32], name: &str| {
        let made = app::keystore::encrypt(&Secret::take(k).expect("a key"), PW, app::keystore::Params::standard(), 1_800_000_000).expect("a key file");
        let at = dir.join(name);
        std::fs::write(&at, &made.json).expect("written");
        at.display().to_string()
    };
    let elsewhere = file([9; 32], "another.json");
    app::register::change(|reg| app::identity::mark(reg, &id, false, true, Some(&elsewhere))).expect("on record");
    assert_eq!(deleted(&id), Err(Some(Known::DeleteUnbacked)), "a key file of another key is no way back to this one");
    assert_eq!(app::identity::outside_words(&row(&id)), [Role::Author], "the seat a handover on record would let go");
    let own = file(KEY, "own.json");
    app::register::change(|reg| app::identity::mark(reg, &id, false, true, Some(&own))).expect("on record");
    assert_eq!(deleted(&id), Ok(()), "its own key file is");
    assert_eq!(slot(), None);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn deleting_an_identity_halfway_through_a_change_of_words_takes_the_words_taking_over_too() {
    if super::alone_in(module_path!(), "deleting_an_identity_halfway_through_a_change_of_words_takes_the_words_taking_over_too") {
        return;
    }
    super::vault_open();
    let mut shell = Shell::boot(zikaron_ui::skin::dress(&zikaron_ui::egui::Context::default()));
    import(&mut shell, ImportForm::Words(PRIMARY.into()), "primary");
    let id = import(&mut shell, ImportForm::Words(WORDS.into()), "halfway");
    let entropy = app::cryptx::entropy_of("legal winner thank year wave sausage worth useful legal winner thank yellow").expect("the words");
    app::keybox::put(&app::places::seed_next_slot(&id), &entropy).expect("the words taking over");
    assert_eq!(deleted(&id), Ok(()));
    for slot in app::places::word_slots(&id) {
        assert!(!app::keybox::present(&slot).expect("the vault reads"), "victim: one who brings the identity back and is carried on with words long gone: {slot}");
    }
}
