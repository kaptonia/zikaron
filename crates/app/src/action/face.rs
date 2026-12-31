use super::*;
use crate::fault::{Fault, Known};
use zikaron_glue::face::Table;
use zikaron_glue::facegate::{self as gate, Barred, Consented, Reseat};

pub(crate) fn barred(b: Barred) -> Fault {
    let k = match b.code() {
        "NO_GENESIS" => Known::NoGenesis,
        "FACE_UNWRITABLE" => Known::FaceUnwritable,
        "FACE_UNREAD" => Known::FaceUnread,
        "FACE_ROTATING" => Known::FaceRotating,
        "FACE_NO_HOME" => Known::FaceNoHome,
        "FACE_HOME_CHAIN" => Known::FaceHomeChain,
        "FACE_ROW" => Known::FaceRow,
        "CONSENT_REFUSED" => Known::ConsentRefused,
        "ADDRESS_SHAPE" => Known::AddressShape,
        "CONTENT_SHAPE" => Known::ContentShape,
        "FACE_SEALED" => Known::FaceSealed,
        _ => Known::SubjectMissing,
    };
    let f = Fault::known(k, b.detail()).owned(crate::fault::Owned::Reason(zikaron_glue::door::Own::Face)).said_as(said_of(&b));
    match b {
        Barred::NoHome { unsent: true, .. } => f.worded(None, Some(crate::lang::Key::FaultNextFaceUnsent)),
        Barred::HomeUnread { .. } => f.worded(Some(crate::lang::Key::FaultWhatFaceHomeUnread), Some(crate::lang::Key::FaultNextFaceHomeUnread)).no_answer(),
        _ => f,
    }
}

pub(crate) fn shown_char(c: char) -> String {
    if matches!(c, ' ' | '\u{a0}' | '\u{3000}') {
        crate::lang::t(crate::lang::Key::FaceSaySpace).to_string()
    } else if c.is_control() || c.is_whitespace() || zikaron_glue::face::names::barred(c) {
        format!("U+{:04X}", c as u32)
    } else {
        c.to_string()
    }
}

pub(crate) fn said_of(b: &Barred) -> Option<crate::lang::Words> {
    use crate::lang::{both_of, fill1, t, Key as L};
    use zikaron_glue::face::Unwritten as U;
    let k = match b {
        Barred::Unwritten(U::HandleChar(c)) => return Some(both_of(|| fill1(L::FaceSayHandleChar, &shown_char(*c)))),
        Barred::Unwritten(U::NameBarred(c)) => return Some(both_of(|| fill1(L::FaceSayNameChar, &shown_char(*c)))),
        Barred::Unwritten(U::Label { member: "platform" }) => L::FaceSayPlatformLabel,
        Barred::Unwritten(U::Label { .. }) => L::FaceSayRoleLabel,
        Barred::Unwritten(U::HandleEnds) => L::FaceSayHandleEnds,
        Barred::Unwritten(U::HandleLength(_)) => L::FaceSayHandleLength,
        Barred::Unwritten(U::NoteLength(_)) => L::FaceSayNoteLength,
        Barred::Unwritten(U::NameLength(_)) => L::FaceSayNameLength,
        Barred::Unwritten(U::SameRoot { member: "from" }) => L::FaceSayFromRoot,
        Barred::Unwritten(U::SameRoot { .. }) => L::FaceSayToRoot,
        Barred::Unwritten(U::Shape | U::NoRoot) => return None,
        Barred::Row(w) if w.starts_with("bound ") => L::FaceSayBound,
        Barred::Row(w) if w.starts_with("not bound ") => L::FaceSayNotBound,
        Barred::Row(w) if w.starts_with("seated ") => L::FaceSaySeated,
        Barred::Row(w) if w.starts_with("queued ") => L::FaceSayQueued,
        Barred::Row(w) if w.starts_with("origin ") => L::FaceSayOrigin,
        Barred::Row(w) if w.starts_with("made ") => L::FaceSayRerootMade,
        Barred::Row(_) => return None,
        Barred::Consent(w) => match w.as_str() {
            "PREFIX" | "FORM" => L::FaceSayNotConsent,
            "ROOT" => L::FaceSayConsentRoot,
            "SIGNER" => L::FaceSayConsentSigner,
            "MISSING" => L::FaceSayNoConsent,
            "FORM role" => L::FaceSayConsentRole,
            "FORM sig" => L::FaceSayConsentSig,
            "FORM root" => L::FaceSayConsentFor,
            _ => return None,
        },
        Barred::HomeChain { outside: true, .. } => L::FaceSayOutside,
        Barred::HomeChain { outside: false, .. } => L::FaceSayStands,
        Barred::Waiting { home: Some(_), .. } => L::FaceSayHomeWritten,
        Barred::Waiting { home: None, .. } => L::FaceSayWritten,
        Barred::Unread(_) | Barred::Rotating { .. } | Barred::NoHome { .. } | Barred::HomeUnread { .. } | Barred::Address(_) | Barred::Subject(_) | Barred::NoEntry(_) | Barred::Sealed { .. } => return None,
    };
    Some(both_of(|| t(k)))
}

fn table_of(shell: &Shell) -> Result<Table, String> {
    match &shell.persona {
        crate::facex::State::Read(b) => Ok(b.table.clone()),
        crate::facex::State::Unread => Err("unread".to_string()),
        crate::facex::State::NotRead(m) => Err(crate::facex::missing_said(m)),
    }
}

pub fn consent_read(shell: &Shell, typed: &str) -> Result<(String, String), Fault> {
    let refused = |w: &str| barred(Barred::Consent(w.to_string()));
    let c = zikaron_glue::face::Consent::parse(typed.trim()).map_err(|_| refused("FORM"))?;
    let root = table_of(shell).ok().and_then(|x| Address::parse(&x.root));
    if root.is_some_and(|r| r.0 != c.root) {
        return Err(refused("ROOT"));
    }
    if !c.holds() {
        return Err(refused("SIGNER"));
    }
    Ok((Address(c.address).hex(), c.role))
}

pub(super) fn ready(shell: &Shell) -> Result<gate::Ready, Fault> {
    shell.may_write_entries()?;
    let home = shell.home.as_ref().ok_or_else(|| Fault::known(Known::NoHome, String::new()))?;
    let items = home.ledger()?.pile()?.items;
    let key = shell.anchor.ok_or_else(|| Fault::known(Known::KeychainMissing, String::new()))?;
    let machine = match &shell.persona {
        crate::facex::State::Read(_) => None,
        crate::facex::State::Unread => Some("unread".to_string()),
        crate::facex::State::NotRead(m) => Some(crate::facex::missing_machine(m)),
    };
    let sent = shell.queue.sent_ids();
    let queued: Vec<String> = shell.queue.items.iter().map(|q| q.id.clone()).collect();
    gate::ready(items, table_of(shell), &key.hex()).map(|r| r.with_sent(sent).with_queued(queued)).map_err(|b| {
        let unread = matches!(b, gate::Barred::Unread(_));
        match (unread, machine) {
            (true, Some(m)) => barred(b).in_machine_words(m),
            _ => barred(b),
        }
    })
}

fn write(shell: &mut Shell, body: zikaron::json::Value) -> Result<(String, Enqueued), Fault> {
    let (head, secret) = ready_to_append(shell)?;
    let sealed = crate::entryx::seal(&secret, zikaron_glue::face::ENTRY_TYPE, head.0 + 1, Some(&head.1), body)?;
    drop(secret);
    let id = land_sealed(shell, sealed)?;
    let n = queue_it(shell, &id);
    Ok((id, n))
}

pub(super) fn face_name(shell: &mut Shell, name: &str) -> Result<(String, Enqueued), Fault> {
    let body = ready(shell)?.persona(name).map_err(barred)?;
    write(shell, body)
}

pub(super) fn face_account(shell: &mut Shell, platform: &str, handle: &str, note: &str) -> Result<(String, Enqueued), Fault> {
    let body = ready(shell)?.account(platform, handle, note).map_err(barred)?;
    write(shell, body)
}

pub(super) fn face_key(shell: &mut Shell, address: &str, role: &str, note: &str, consent: &str, sign_here: bool) -> Result<(String, Enqueued), Fault> {
    let r = ready(shell)?;
    r.home().map_err(barred)?;
    let c = match r.consent(address, role, consent).map_err(barred)? {
        Consented::Have(c) => c,
        Consented::SignHere { address, role } => {
            let key = if sign_here { consent_key(shell, &Address(address))? } else { None };
            let Some(k) = key else { return Err(barred(Barred::Consent("MISSING".to_string()))) };
            let root: [u8; 20] = zikaron::hexfmt::decode(r.writer.root()).and_then(|b| b.try_into().ok()).ok_or_else(|| Fault::known(Known::NoGenesis, String::new()))?;
            r.holding(crate::sign::sign_consent(&k, &root, &role)?).map_err(barred)?
        }
    };
    let body = r.key(&c, note).map_err(barred)?;
    write(shell, body)
}

pub(super) fn face_release(shell: &mut Shell, subject: &str) -> Result<(String, Enqueued), Fault> {
    let body = ready(shell)?.release(subject).map_err(barred)?;
    write(shell, body)
}

pub(super) fn home_first(shell: &mut Shell, chain: u64) -> Applied {
    let r = match home_gates(shell, chain) {
        Ok((r, _)) => r,
        Err(f) => return shell.trouble(f),
    };
    let eps: Vec<crate::chainx::Endpoint> = shell.endpoints.iter().filter(|e| e.chain == chain).cloned().collect();
    let root = shell.home.as_ref().map(|h| h.root().to_path_buf());
    let seat_root: [u8; 20] = zikaron::hexfmt::decode(r.writer.root()).and_then(|b| b.try_into().ok()).unwrap_or([0; 20]);
    let key = shell.anchor.map(|a| a.0).unwrap_or([0; 20]);
    let lineage = gate::lineage_of(&r.items);
    let book = shell.settings.sites(chain).book;
    match shell.tasks.spawn(Kind::Gate, move || {
        crate::chainx::speak();
        crate::chainx::book::seated(&eps, chain, book, &seat_root, &key, &lineage).map_err(|t| Fault::from(t).owned(crate::fault::Owned::Reason(zikaron_glue::door::Own::Face)))?;
        Ok(Done::FaceCleared { root, then: Box::new(Action::FaceHome { chain }) })
    }) {
        Spawned::Started => Applied::Started(Kind::Gate),
        Spawned::InFlight => Applied::Refused(Kind::Gate),
    }
}

fn home_gates(shell: &Shell, chain: u64) -> Result<(gate::Ready, zikaron::json::Value), Fault> {
    let r = ready(shell)?;
    let basis: Vec<u64> = shell.basis_chains().iter().map(|(c, _, _)| *c).collect();
    let body = r.opening(chain, &basis).map_err(barred)?;
    Ok((r, body))
}

pub fn face_cleared(shell: &mut Shell, root: Option<std::path::PathBuf>, then: Action) -> Option<Applied> {
    let here = shell.home.as_ref().map(|h| h.root().to_path_buf());
    if here != root {
        return None;
    }
    let Action::FaceHome { chain } = then else { return Some(apply(shell, then)) };
    trace::mark(Feature::H2);
    let written = home_gates(shell, chain).and_then(|(_, body)| write(shell, body));
    Some(match written {
        Ok((id, q)) => Applied::Queued { id, queued: q.queued, next: q.next },
        Err(f) => shell.trouble(f),
    })
}

pub fn unseated(items: &[Vec<u8>], state: &crate::facex::State) -> Option<usize> {
    unseated_of(&face_entries(items), state)
}

pub fn face_entries(items: &[Vec<u8>]) -> Vec<gate::LedgerFace> {
    gate::ledger_faces(items)
}

pub fn unseated_of(faces: &[gate::LedgerFace], state: &crate::facex::State) -> Option<usize> {
    let table = match state {
        crate::facex::State::Read(b) => Some(&b.table),
        _ => None,
    };
    gate::unseated(faces, table)
}

pub(super) fn face_reseat(shell: &mut Shell, entry: &str) -> Result<Applied, Fault> {
    let r = ready(shell)?;
    let queue = shell.queue.clone();
    let again = r.reseat(entry, |id| queue.has(id)).map_err(barred)?;
    let id = match &again {
        Reseat::Home { id, .. } | Reseat::Body { id, .. } => id.clone(),
    };
    let office_signed = r.items.iter().filter_map(|b| zikaron_glue::book::check(b).ok()).any(|e| e.id_hex().eq_ignore_ascii_case(&id) && e.author.eq_ignore_ascii_case(&r.table.office));
    let on_chain = shell.queue.anchored_here(&id) || shell.audit.as_ref().is_some_and(|a| crate::ledgerx::anchored_of(&a.report).iter().any(|(h, _)| h.eq_ignore_ascii_case(&id)));
    if office_signed && !on_chain {
        let (landed, q) = super::ledger::enqueue(shell, &id);
        if landed {
            return Ok(Applied::Queued { id, queued: q.queued, next: q.next });
        }
    }
    if let Some(home) = shell.home.as_ref() {
        let (_, q) = crate::queue::amend(home, |q| q.drop_ids(std::slice::from_ref(&id)))?;
        shell.queue = q;
    }
    match again {
        Reseat::Home { chain, .. } => Ok(home_first(shell, chain)),
        Reseat::Body { body, .. } => {
            let (id, q) = write(shell, body)?;
            Ok(Applied::Queued { id, queued: q.queued, next: q.next })
        }
    }
}

pub(super) fn face_consent(shell: &mut Shell, identity: &str, role: &str) -> Result<String, Fault> {
    let text = identity.trim();
    let hex = text.strip_prefix(zikaron_glue::face::MARKER_PREFIX).unwrap_or(text);
    let root = Address::parse(hex).ok_or_else(|| Fault::known(Known::ConsentRefused, "FORM root".to_string()).said_as(said_of(&Barred::Consent("FORM root".to_string()))))?;
    let key = signing_key(shell, crate::sign::Use::Sign(crate::sign::Face::Consent))?;
    Ok(crate::sign::sign_consent(&key, &root.0, role.trim())?.text())
}

pub(super) fn face_reroot(shell: &mut Shell, to: &str) -> Result<(String, Enqueued), Fault> {
    let body = ready(shell)?.reroot(to, "").map_err(barred)?;
    write(shell, body)
}

pub(super) fn face_origin(shell: &mut Shell, from: &str) -> Result<(String, Enqueued), Fault> {
    let body = ready(shell)?.origin(from, "").map_err(barred)?;
    write(shell, body)
}

pub fn reroot_row(chain: u64) -> Result<&'static crate::deploy::Deployment, Fault> {
    crate::deploy::KNOWN.iter().find(|d| d.chain_id == chain && zikaron_anchor::book::at(chain).is_some()).ok_or_else(|| barred(Barred::HomeChain { outside: true, chain }).said_as(Some(crate::lang::both_of(|| crate::lang::t(crate::lang::Key::FaceSayNoRegistry)))))
}

pub fn reroot_nodes(settings: &crate::settings::Settings, chain: u64) -> Result<Vec<String>, Fault> {
    let row = reroot_row(chain)?;
    Ok(super::archive::chain_nodes(settings, chain, row))
}

pub(super) fn reroot_make(shell: &mut Shell, answers: &[(usize, crate::secret::Secret)], label: &str, chain: u64) -> Result<Applied, Fault> {
    let row = reroot_row(chain)?;
    let r = ready(shell)?;
    let old = Address::parse(r.writer.root()).ok_or_else(|| Fault::known(Known::NoGenesis, String::new()))?;
    if let Some(made) = shell.identities.as_ref().and_then(|reg| reg.rows.iter().find(|x| x.reroot_of == Some(old)).map(|x| x.id.clone())) {
        return Err(barred(Barred::Row(format!("made {made}"))));
    }
    let nodes = reroot_nodes(&shell.settings, chain)?;
    let Some(f) = shell.new_words.as_ref() else {
        return Err(Fault::known(Known::PhraseConfirm, String::new()));
    };
    crate::identity::confirm(f, answers)?;
    let f = f.twin();
    let label = label.trim().to_string();
    let name = row.name;
    Ok(vault(shell, move || {
        let made = crate::register::change(|reg| {
            let was = reg.current.clone();
            let made = crate::identity::add_words(reg, &f, true, &label)?;
            crate::identity::choose_network(reg, &made.id, name)?;
            let row = reg.rows.iter_mut().find(|x| x.id == made.id).ok_or_else(|| Fault::known(Known::NoIdentity, made.id.clone()))?;
            row.reroot_of = Some(old);
            if !label.is_empty() {
                row.label = label.clone();
            }
            let made = row.clone();
            reg.current = was;
            Ok(made)
        })?;
        if let Some(dir) = made.home(crate::roles::Role::Author) {
            let home = crate::home::Home::open_or_create(&dir)?;
            let mut s = crate::settings::Settings::read(&home).unwrap_or_default();
            super::archive::reroot_network(&mut s, row, nodes);
            s.write(&home)?;
        }
        Ok(crate::task::Vault::RerootMade { id: made.id })
    }))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeeReading {
    pub chain: u64,
    pub to: Address,
    pub has: u128,
    pub need: u128,
    pub give: u128,
    pub office_has: u128,
    pub cost: u128,
    pub sent: Option<String>,
}

impl FeeReading {
    pub fn met(&self) -> bool {
        self.has >= self.need
    }

    pub fn can_send(&self) -> bool {
        self.office_has >= self.give.saturating_add(self.cost)
    }
}

pub fn reroot_reading(eps: &[crate::chainx::Endpoint], chain: u64, registry: Address, entry: &[u8], calls: usize, to: Address, office: Address) -> Result<FeeReading, Fault> {
    let call = zikaron_send::one::Call { chain, to: registry.0, value: 0, data: zikaron_anchor::send::carried_calldata(entry), again: zikaron_send::one::Again::Same };
    let (_, fees) = zikaron_send::one::estimate(eps, &to.0, &call)?;
    let need = fees.cap_wei().saturating_mul(2).saturating_mul(calls as u128);
    let (has, _) = crate::chainx::balance(eps, chain, &to)?;
    let (office_has, _) = crate::chainx::balance(eps, chain, &office)?;
    let give = need.saturating_add(need / 4).saturating_sub(has);
    let transfer = zikaron_send::one::Call::transfer(chain, to.0, give.max(1));
    let (_, tf) = zikaron_send::one::estimate(eps, &office.0, &transfer)?;
    let cost = tf.cap_wei();
    Ok(FeeReading { chain, to, has, need, give, office_has, cost, sent: None })
}

pub(super) fn reroot_fee(shell: &mut Shell, go: bool) -> Result<Spawned, Fault> {
    let pair = shell.face_pair.clone().filter(|p| p.side == crate::facex::Side::Old).ok_or_else(|| barred(Barred::Unread("pair".to_string())))?;
    let chain = pair.other_chain.ok_or_else(|| barred(Barred::Unread("chain".to_string())))?;
    let registry = reroot_row(chain)?.registry_address();
    let eps: Vec<crate::chainx::Endpoint> = reroot_nodes(&shell.settings, chain)?.iter().map(|u| crate::chainx::Endpoint::at(chain, u.as_str())).collect();
    let urls: Vec<crate::chainx::NodeAddr> = eps.iter().map(|e| e.url.clone()).collect();
    let r = ready_or_sealed(shell)?;
    let entry = gate::written_reroot(&r.0).and_then(|(id, _)| r.0.iter().find(|b| zikaron::hexfmt::encode(&zikaron::cryptox::sha256(b)) == id).cloned()).ok_or_else(|| barred(Barred::NoEntry("reroot".to_string())))?;
    let calls = 2 + r.1;
    let office = shell.anchor.ok_or_else(|| Fault::known(Known::KeychainMissing, String::new()))?;
    let to = pair.other;
    let (current, ask) = if go { (Some(signing_key(shell, crate::sign::Use::Anchor)?), Some(crate::exitgate::ask_of(shell)?)) } else { (None, None) };
    Ok(shell.tasks.spawn(Kind::RerootFee, move || {
        crate::chainx::speak();
        let read = || reroot_reading(&eps, chain, registry, &entry, calls, to, office);
        let now = read()?;
        let (Some(current), Some(ask)) = (current, ask) else { return Ok(Done::RerootFee(now)) };
        if now.met() || now.give == 0 {
            return Ok(Done::RerootFee(now));
        }
        if !now.can_send() {
            return Err(Fault::known(Known::InsufficientFunds, format!("{chain} {} < {}", now.office_has, now.give.saturating_add(now.cost))));
        }
        let pass = crate::exitgate::pass_touching(&ask, &crate::exitgate::Touches::None)?;
        let fund = zikaron_send::one::Call::transfer(chain, to.0, now.give);
        let (_, ff) = zikaron_send::one::estimate(&eps, &office.0, &fund)?;
        let fell = zikaron_send::one::send(zikaron_send::one::Through::Gate(&pass), &crate::home::machine_dir()?, &urls, &fund, &current, ff, std::time::Duration::from_secs(60))?;
        if fell.status != 1 {
            return Err(super::rotate::failed_in_block(&fell, ff.gas_limit));
        }
        let mut after = read()?;
        after.sent = Some(fell.tx.clone());
        Ok(Done::RerootFee(after))
    }))
}

fn ready_or_sealed(shell: &Shell) -> Result<(Vec<Vec<u8>>, usize), Fault> {
    let home = shell.home.as_ref().ok_or_else(|| Fault::known(Known::NoHome, String::new()))?;
    let items = home.ledger()?.pile()?.items;
    let t = table_of(shell).map_err(|w| barred(Barred::Unread(w)))?;
    Ok((items, usize::from(t.persona.is_some()) + t.faces.iter().filter(|r| r.bound && !matches!(r.named, zikaron_glue::face::Named::Persona(_))).count()))
}

pub(super) fn joined_read(shell: &mut Shell, root: &str, to: &str) -> Result<Spawned, Fault> {
    let a = Address::parse(root.trim()).ok_or_else(|| barred(Barred::Address(root.trim().to_string())))?;
    let b = Address::parse(to.trim()).ok_or_else(|| barred(Barred::Address(to.trim().to_string())))?;
    let eps = shell.endpoints.clone();
    let chains = shell.basis_sites();
    let local = |x: &Address| shell.identities.as_ref().and_then(|reg| reg.rows.iter().find(|r| r.address(crate::roles::Role::Author) == Some(*x)).map(|r| r.id.clone()));
    let (ia, ib) = (local(&a), local(&b));
    Ok(shell.tasks.spawn(Kind::FaceJoined, move || {
        let first = crate::facex::pair_read(&eps, &chains, crate::facex::Side::New, a, ia);
        let second = crate::facex::pair_read(&eps, &chains, crate::facex::Side::Old, b, ib);
        Ok(Done::FaceJoined(Box::new(crate::facex::Joined { first, second })))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zikaron_glue::door::Reply;
    use zikaron_glue::face::Unwritten as U;

    fn said(b: Barred) -> (String, String) {
        let f = barred(b);
        let zh = crate::lang::both_of(|| f.human().to_string());
        (zh.zh, zh.en)
    }

    #[test]
    fn each_face_refusal_says_its_own_sentence_and_its_code_and_detail_stay() {
        let id = format!("0x{}", "ab".repeat(32));
        let forms: Vec<(Barred, &str, &str)> = vec![
            (Barred::Unwritten(U::Label { member: "role" }), "FACE_UNWRITABLE", "角色只能使用小写字母、数字或连字符。"),
            (Barred::Unwritten(U::Label { member: "platform" }), "FACE_UNWRITABLE", "平台只能使用小写字母、数字或连字符。"),
            (Barred::Unwritten(U::HandleChar('林')), "FACE_UNWRITABLE", "账号名里不能有「林」:只能使用英文字母、数字与常见符号。"),
            (Barred::Unwritten(U::HandleChar('\u{3000}')), "FACE_UNWRITABLE", "账号名里不能有「空格」:只能使用英文字母、数字与常见符号。"),
            (Barred::Unwritten(U::HandleChar('\t')), "FACE_UNWRITABLE", "账号名里不能有「U+0009」:只能使用英文字母、数字与常见符号。"),
            (Barred::Unwritten(U::HandleEnds), "FACE_UNWRITABLE", "账号名的开头和结尾不能是空格。"),
            (Barred::Unwritten(U::HandleLength(129)), "FACE_UNWRITABLE", "账号名要 1 至 128 个字符。"),
            (Barred::Unwritten(U::NoteLength(281)), "FACE_UNWRITABLE", "附言太长:至多 280 字节(约 90 个汉字)。"),
            (Barred::Unwritten(U::NameLength(33)), "FACE_UNWRITABLE", "显示名要 1 至 32 个字。"),
            (Barred::Unwritten(U::NameBarred(' ')), "FACE_UNWRITABLE", "显示名里不能有「空格」。"),
            (Barred::Unwritten(U::NameBarred('\u{200D}')), "FACE_UNWRITABLE", "显示名里不能有「U+200D」。"),
            (Barred::Unwritten(U::NameBarred('\u{E000}')), "FACE_UNWRITABLE", "显示名里不能有「U+E000」。"),
            (Barred::Unwritten(U::SameRoot { member: "to" }), "FACE_UNWRITABLE", "不能换根到此身份自己。"),
            (Barred::Unwritten(U::SameRoot { member: "from" }), "FACE_UNWRITABLE", "起源不能是此身份自己。"),
            (Barred::Row(format!("bound account x alice")), "FACE_ROW", "此项已关联。"),
            (Barred::Row(format!("bound key {id} payout")), "FACE_ROW", "此项已关联。"),
            (Barred::Row(format!("not bound {id}")), "FACE_ROW", "此项未关联,无从解除。"),
            (Barred::Row(format!("seated {id}")), "FACE_ROW", "该条目已生效,无需重签。"),
            (Barred::Row(format!("queued {id}")), "FACE_ROW", "该条目已在待上链队列中,请先上链。"),
            (Barred::Row(format!("origin {id}")), "FACE_ROW", "该根已写入过起源。"),
            (Barred::Row(format!("made {id}")), "FACE_ROW", "此身份已换根,新身份已在本机。"),
            (Barred::Consent("PREFIX".into()), "CONSENT_REFUSED", "这不是一份同意文本。"),
            (Barred::Consent("FORM".into()), "CONSENT_REFUSED", "这不是一份同意文本。"),
            (Barred::Consent("ROOT".into()), "CONSENT_REFUSED", "该同意是签给其他身份的。"),
            (Barred::Consent("SIGNER".into()), "CONSENT_REFUSED", "该同意不是此地址签的。"),
            (Barred::Consent("MISSING".into()), "CONSENT_REFUSED", "尚无同意:请粘贴对方签出的同意文本。"),
            (Barred::Consent("FORM role".into()), "CONSENT_REFUSED", "该同意中的角色格式无效。"),
            (Barred::Consent("FORM sig".into()), "CONSENT_REFUSED", "该同意中的签名不完整。"),
            (Barred::HomeChain { outside: true, chain: 31_338 }, "FACE_HOME_CHAIN", "该链不在此账本的网络中。"),
            (Barred::HomeChain { outside: false, chain: 1 }, "FACE_HOME_CHAIN", "世系链已是该链。"),
            (Barred::Waiting { entry: id.clone(), home: Some(1) }, "FACE_HOME_CHAIN", "该链的立链条目已写入,请等待它上链。"),
            (Barred::Waiting { entry: id.clone(), home: None }, "FACE_ROW", "此项已写入,请等待它上链。"),
        ];
        let mut ens = std::collections::BTreeSet::new();
        for (b, code, zh) in forms {
            let detail = b.detail();
            let f = barred(b.clone());
            assert_eq!(f.which().map(|k| k.as_str()), Some(code), "{b:?}");
            assert_eq!(f.tail(), detail, "{b:?}: the detail machines read stays");
            let (z, e) = said(b.clone());
            assert_eq!(z, zh, "{b:?}");
            assert!(!e.is_empty() && e != z, "{b:?}: an English sentence of its own");
            ens.insert(e);
            let Reply::Refused { code: door, zh: door_zh, .. } = crate::door::refused(&f) else { panic!("{b:?}: refused through the door") };
            assert_eq!(door, code);
            let known = f.which().expect("known");
            assert!(door_zh.starts_with(crate::lang::both_of(|| crate::lang::t(known.what())).zh.trim_end_matches('。')), "{b:?}: the door's words as today: {door_zh}");
        }
        assert!(ens.len() >= 26, "the sentences differ form by form: {ens:?}");
        for b in [Barred::Unwritten(U::Shape), Barred::Row("other".into()), Barred::Consent("other".into())] {
            let f = barred(b.clone());
            let known = f.which().expect("known");
            assert_eq!(f.human(), crate::lang::t(known.what()), "{b:?}: a form outside the table keeps the code's sentence");
        }
    }

    #[test]
    fn a_role_not_a_label_says_the_same_sentence_on_both_roads() {
        let key = crate::key::Secret::take([0x42; 32]).expect("a key");
        let here = crate::sign::sign_consent(&key, &[0x11; 20], "Release").expect_err("refused");
        let gate = barred(Barred::Unwritten(U::Label { member: "role" }));
        assert_eq!(here.which(), gate.which());
        assert_eq!(here.tail(), "role Release", "the road that signs here keeps its detail");
        let both = |f: &Fault| crate::lang::both_of(|| f.human().to_string());
        assert_eq!(both(&here), both(&gate));
        assert_eq!(both(&here).zh, "角色只能使用小写字母、数字或连字符。");
    }

    #[test]
    fn a_registry_missing_on_the_chain_and_a_marker_not_read_say_their_own_sentence() {
        let f = reroot_row(31_338).expect_err("no registry");
        assert_eq!((f.which().map(|k| k.as_str()), f.tail()), (Some("FACE_HOME_CHAIN"), "outside 31338"));
        assert_eq!(crate::lang::both_of(|| f.human().to_string()).zh, "该链上没有可用的登记合约。");
        let words = said_of(&Barred::Consent("FORM root".into())).expect("a sentence");
        assert_eq!(words.zh, "身份地址或标记格式无效。");
        assert_eq!(shown_char('a'), "a");
        assert_eq!(shown_char('\u{FE0F}'), "U+FE0F");
    }
}
