use super::words::{appearance_label, cli_anchor_label, eth_held, human_summary, id_name, id_seat_key, label_human, network_label, proxy_label, size_say, verdict_human, zone_label};
use super::{width, Seen};
use crate::action::{Action, Applied};
use crate::fault::{Fault, Known};
use crate::lang::{fill1, fill2, fill3, t, Key};
use crate::shell::Shell;
use crate::task::{Done, Kind};
use Voice as Tone;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Note,
    Bad,
    Alert,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    Copy(String),
    OldData,
    CliSwitches,
    UpdateFetch,
    UpdateOpen,
    Task(Kind),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub next: String,
    pub raw: String,
    pub voice: Voice,
    pub keys: Vec<(String, Press)>,
    pub stays: bool,
}

impl Line {
    pub fn plain(text: impl Into<String>, voice: Voice) -> Line {
        Line::full(text, "", "", voice)
    }

    pub fn full(text: impl Into<String>, next: impl Into<String>, raw: impl Into<String>, voice: Voice) -> Line {
        Line { text: text.into(), next: next.into(), raw: raw.into(), voice, keys: Vec::new(), stays: false }
    }
}

pub struct Ctx<'a> {
    pub shell: &'a Shell,
    pub word: Option<Key>,
    pub label: &'a str,
    pub deleted: Option<String>,
    pub landing: Option<String>,
    pub quiet_wait: bool,
}

impl<'a> Ctx<'a> {
    pub fn of(shell: &'a Shell) -> Ctx<'a> {
        Ctx { shell, word: None, label: "", deleted: None, landing: None, quiet_wait: false }
    }
}

pub fn settle(shell: &mut Shell, a: &Applied) {
    use crate::shell::Reread;
    match a {
        Applied::Genesised { .. } | Applied::Annotated(_) | Applied::Recorded { .. } | Applied::RecordedBatch { .. } | Applied::Queued { .. } | Applied::Revoked { .. } | Applied::GrantsMigrated { .. } | Applied::Moved { .. } | Applied::Upgraded { .. } => shell.reread(Reread::Wrote),
        Applied::Retracted { .. } | Applied::Granted { .. } => shell.reread(Reread::WroteGrant),
        Applied::SendAsked { .. } => shell.attention = true,
        _ => {}
    }
}

pub fn next_of(a: &Applied) -> Option<crate::action::Next> {
    match a {
        Applied::Genesised { next, .. }
        | Applied::Recorded { next, .. }
        | Applied::RecordedBatch { next, .. }
        | Applied::Queued { next, .. }
        | Applied::Granted { next, .. }
        | Applied::Revoked { next, .. }
        | Applied::GrantsMigrated { next, .. }
        | Applied::Upgraded { next, .. }
        | Applied::Retracted { next, .. } => Some(*next),
        _ => None,
    }
}

pub fn applied(a: &Applied, ctx: &Ctx<'_>) -> Option<Line> {
    let seen = Seen { shell: ctx.shell };
    let (said, tone) = match a.clone() {
        Applied::Shown(_) | Applied::ChainsListed(_) | Applied::KitsListed(_) => (String::new(), Tone::Note),
        Applied::Consented { .. } | Applied::UpgradeWalked { .. } => (String::new(), Tone::Note),
        Applied::RerootMade { .. } => (String::new(), Tone::Note),
        Applied::SeatKept(_) => (String::new(), Tone::Note),
        Applied::CliPassAdded { .. } => (String::new(), Tone::Note),
        Applied::CliPassDropped { .. } => (t(Key::SaidCliPassDropped).to_string(), Tone::Note),
        Applied::Started(_) => (String::new(), Tone::Note),
        Applied::Refused(k) => (fill1(Key::SaidInFlight, t(ctx.word.unwrap_or_else(|| seen.kind_word(k)))), Tone::Bad),
        Applied::Stopped(r) => (fill1(Key::SaidReaped, &r.joined.to_string()), Tone::Note),
        Applied::Seated(r) => (fill1(Key::SaidSeated, t(id_seat_key(r))), Tone::Note),
        Applied::Identities(_) | Applied::FreshWords | Applied::WordsShown | Applied::WordsHidden => (String::new(), Tone::Note),
        Applied::Unlocked | Applied::LockedUp => (String::new(), Tone::Note),
        Applied::PinChanged => (t(Key::SaidPinChanged).to_string(), Tone::Note),
        Applied::AutoAnchor(on) => (fill1(Key::SaidAutoAnchor, t(if on { Key::On } else { Key::Off })), Tone::Note),
        Applied::HideLocalDeletions(on) => (fill1(Key::SaidHideLocalDeletions, t(if on { Key::On } else { Key::Off })), Tone::Note),
        Applied::ShowReleased(on) => (fill1(Key::SaidShowReleased, t(if on { Key::On } else { Key::Off })), Tone::Note),
        Applied::NetworkChosen { name, .. } => (fill1(Key::SaidNetworkChosen, &network_label(&name)), Tone::Note),
        Applied::AutoLockSet { on: true, secs } => (fill1(Key::SaidAutoLockOn, &(secs / 60).to_string()), Tone::Note),
        Applied::AutoLockSet { on: false, .. } => (t(Key::SaidAutoLockOff).to_string(), Tone::Note),
        Applied::PrimarySet { id } => (fill1(Key::SaidPrimarySet, &seen.id_name(&id)), Tone::Note),
        Applied::BackupRestored(done) => {
            let said = format!("{} · {}", t(Key::SaidBackupRestored), backup_content(&done.summary));
            let aside: Vec<String> = done.aside.iter().map(|at| fill1(Key::SaidOldDataAside, &at.display().to_string())).collect();
            if aside.is_empty() {
                (said, Tone::Note)
            } else {
                return Some(Line::full(said, aside.join(" · "), "", Tone::Note));
            }
        }
        Applied::Resumed(_) | Applied::CaughtUp { .. } => (String::new(), Tone::Note),
        Applied::KeyboxReset => (t(Key::SaidKeyboxReset).to_string(), Tone::Note),
        Applied::MachineAside { to, .. } => (fill1(Key::SaidMachineAside, &to), Tone::Note),
        Applied::Recovered => (t(Key::SaidRecovered).to_string(), Tone::Note),
        Applied::FreshDropped => (String::new(), Tone::Note),
        Applied::IdentityMade { restored, id, .. } => {
            let name = if ctx.label.trim().is_empty() { seen.id_name(&id) } else { ctx.label.trim().to_string() };
            if !restored && ctx.shell.unfetched.is_some() {
                return Some(Line::full(fill1(Key::SaidIdentityMade, &name), t(Key::ChainOnlyRestore), "", Tone::Note));
            } else {
                (if restored { t(Key::SaidKeyRestoredPlain).to_string() } else { fill1(Key::SaidIdentityMade, &name) }, Tone::Note)
            }
        }
        Applied::IdentityNamed { label: name, .. } => {
            if name.is_empty() {
                (t(Key::SaidNameCleared).to_string(), Tone::Note)
            } else {
                (fill1(Key::SaidRenamed, &name), Tone::Note)
            }
        }
        Applied::IdentitySwitched { id } => (fill1(Key::SaidIdentitySwitched, &seen.id_name(&id)), Tone::Note),
        Applied::IdentityKept { .. } => (String::new(), Tone::Note),
        Applied::IdentityDeleted { .. } => (fill1(Key::SaidIdentityDeleted, &ctx.deleted.clone().unwrap_or_else(|| t(Key::Unnamed).to_string())), Tone::Note),
        Applied::KeyBackedUp { path, .. } => (fill1(Key::SaidKeyBackedUp, &width::file_name(&path)), Tone::Note),
        Applied::FactsForgotten { .. } => (t(Key::SaidRecheckAll).to_string(), Tone::Note),
        Applied::Homed { root, mode } => (fill2(Key::SaidHomed, &width::file_name(&root), t(if mode.writable() { Key::NoteWriter } else { Key::NoteReader })), Tone::Note),
        Applied::Migrated { root } => (fill1(Key::SaidMigrated, &width::file_name(&root)), Tone::Note),
        Applied::Capped(n) => (fill1(Key::SaidCapped, &size_say(n)), Tone::Note),
        Applied::Mirrored { path, entries, added, topped_up } => (
            if topped_up { fill2(Key::SaidMirrorToppedUp, &added.to_string(), &width::file_name(&path)) } else { fill2(Key::SaidMirrored, &entries.to_string(), &width::file_name(&path)) },
            Tone::Note,
        ),
        Applied::Endpoints(n) => (fill1(Key::SaidEndpoints, &n.to_string()), Tone::Note),
        Applied::LogAsks(_) => (String::new(), Tone::Note),
        Applied::RestMode(on) => (t(if on { Key::SaidRestOn } else { Key::SaidRestOff }).to_string(), Tone::Note),
        Applied::RestAdded { base } => (fill1(Key::SaidRestAdded, &zikaron_net::sayable(&base)), Tone::Note),
        Applied::RestKeyed { base } => (fill1(Key::SaidRestKeyed, &zikaron_net::sayable(&base)), Tone::Note),
        Applied::RestRemoved { .. } => (t(Key::SaidRestRemoved).to_string(), Tone::Note),
        Applied::LogIndexAdded { url, .. } => (fill1(Key::SaidLogIndexAdded, &zikaron_net::sayable(&url)), Tone::Note),
        Applied::LogIndexRemoved { .. } => (t(Key::SaidLogIndexRemoved).to_string(), Tone::Note),
        Applied::Genesised { .. } => {
            (t(Key::SaidGenesisedPlain).to_string(), Tone::Note)
        }
        Applied::AdoptedInPlace { entries, linked, label } => (fill3(Key::SaidAdopted, &entries.to_string(), &linked.to_string(), &label_human(&label)), Tone::Note),
        Applied::Opened { .. } => {
            (String::new(), Tone::Note)
        }
        Applied::Annotated(_) => {
            (t(Key::SaidAnnotated).to_string(), Tone::Note)
        }
        Applied::Retracted { queued, local, .. } => {
            if local {
                (t(Key::SaidRetractedLocal).to_string(), Tone::Note)
            } else {
                (fill1(Key::SaidRetracted, &queued.to_string()), Tone::Note)
            }
        }
        Applied::Every(n) => (fill1(Key::SaidAuditEvery, &n.to_string()), Tone::Note),
        Applied::Took { .. } => (String::new(), Tone::Note),
        Applied::Recorded { queued, .. } => {
            (fill1(Key::SaidQueued, &queued.to_string()), Tone::Note)
        }
        Applied::RecordedBatch { ids, stopped, queued, .. } => {
            match stopped {
                None => (fill2(Key::SaidBatch, &ids.len().to_string(), &queued.to_string()), Tone::Note),
                Some((i, p, f)) => {
                    let said = fill3(Key::SaidBatchStopped, &ids.len().to_string(), &(i + 1).to_string(), &format!("{} · {}", width::file_name(&p), f.human()));
                    return Some(Line::full(said, "", f.shown(), Tone::Bad));
                }
            }
        }
        Applied::GrantCode { .. } => (String::new(), Tone::Note),
        Applied::KitLinked { link, .. } => (fill1(Key::SaidKitLinked, &link.unwrap_or_else(|| t(Key::KitNoLink).to_string())), Tone::Note),
        Applied::KitDropped { kept, .. } => {
            match kept.first() {
                Some((path, _)) => (fill1(Key::SaidKitDroppedProofsKept, path), Tone::Note),
                None => (t(Key::SaidKitDroppedPlain).to_string(), Tone::Note),
            }
        }
        Applied::Registered { path } => (fill1(Key::SaidRepo, &width::file_name(&path)), Tone::Note),
        Applied::Since { grew, .. } => (fill1(Key::SaidSincePlain, &grew.map(|n| n.to_string()).unwrap_or_else(|| t(Key::RepoUnknown).to_string())), Tone::Note),
        Applied::Gas { gas, .. } => (fill1(Key::SaidGas, &gas.to_string()), Tone::Note),
        Applied::Picked { items, pulled } => (fill2(Key::SaidPicked, &items.to_string(), &pulled.to_string()), Tone::Note),
        Applied::Queued { queued, .. } => {
            (fill1(Key::SaidQueued, &queued.to_string()), Tone::Note)
        }
        Applied::Granted { queued, .. } => {
            (fill1(Key::SaidGranted, &queued.to_string()), Tone::Note)
        }
        Applied::GrantFileExported { path, why, .. } => {
            let second = why.say().map(|k| fill1(k, &width::file_name(&path))).unwrap_or_default();
            return Some(Line::full(grant_file_said(&path), second, "", Tone::Note));
        }
        Applied::ChainRemoved { .. } => (String::new(), Tone::Note),
        Applied::PublishSet { url, .. } => match url {
            Some(u) => (fill1(Key::SaidPublishSet, &u), Tone::Note),
            None => (t(Key::SaidPublishCleared).to_string(), Tone::Note),
        },
        Applied::Clashed(n) => {
            (fill1(Key::SaidClashed, &n.to_string()), if n > 0 { Tone::Bad } else { Tone::Note })
        }
        Applied::Revoked { notice: Some(n), .. } => {
            if n.withdrawn {
                (t(Key::SaidWithdrawn).to_string(), Tone::Note)
            } else {
                (t(Key::SaidNotNoticed).to_string(), Tone::Bad)
            }
        }
        Applied::Revoked { queued, .. } => {
            (fill1(Key::SaidRevoked, &queued.to_string()), Tone::Note)
        }
        Applied::GrantsMigrated { count, queued, .. } => {
            (fill2(Key::SaidGrantsMigrated, &count.to_string(), &queued.to_string()), Tone::Note)
        }
        Applied::Storied { grant: _, revocations } => (fill1(Key::SaidStoried, &revocations.to_string()), Tone::Note),
        Applied::Rotated { .. } => (String::new(), Tone::Note),
        Applied::Moved { .. } => {
            (String::new(), Tone::Note)
        }
        Applied::Upgraded { .. } => {
            (String::new(), Tone::Note)
        }
        Applied::Snapshot { path, .. } => (fill1(Key::SaidSnapshotPlain, &width::file_name(&path)), Tone::Note),
        Applied::HeldPartly { ids, refused, renewed, .. } => {
            let from = ctx.shell.faults.len().saturating_sub(refused);
            let why = ctx.shell.faults[from..].iter().map(|f| [f.human().to_string(), f.shown()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ")).collect::<Vec<_>>().join("\n");
            return Some(Line::full(held_said(ids.len(), renewed, refused), "", why, Tone::Bad));
        }
        Applied::Held { ids, renewed, .. } => (held_said(ids.len(), renewed, 0), Tone::Note),
        Applied::HeldRenewed { .. } => (t(Key::SaidHeldRenewed).to_string(), Tone::Note),
        Applied::HeldNoted { .. } => (String::new(), Tone::Note),
        Applied::Upstream { grant } => {
            let issuer = seen.held_issuer_name(&grant);
            (fill1(Key::SaidUpstream, &issuer), Tone::Note)
        }
        Applied::ReviewEvery(n) => (fill1(Key::SaidReviewEvery, &n.to_string()), Tone::Note),
        Applied::Spoken(l) => (fill1(Key::SaidLang, l.label()), Tone::Note),
        Applied::Zoned(z) => (fill1(Key::SaidZone, zone_label(z)), Tone::Note),
        Applied::Appeared(a) => (fill1(Key::SaidAppearance, appearance_label(&a)), Tone::Note),
        Applied::ProxySet(c) => (fill1(Key::SaidProxy, &proxy_label(&c)), Tone::Note),
        Applied::CliPathRead(_) => (String::new(), Tone::Note),
        Applied::CliAnchorSet(to) => (fill1(Key::SaidCliAnchor, t(cli_anchor_label(to))), Tone::Note),
        Applied::Update(crate::update::Did::Shown(at)) => (fill1(Key::UpdatePackageAt, &at), Tone::Note),
        Applied::Update(crate::update::Did::Unmatched(v)) => {
            return Some(Line::full(fill1(Key::UpdateSumsFailed, &crate::update::shown(v)), t(Key::UpdateDeletedSmall), "", Tone::Bad));
        }
        Applied::Update(_) => (String::new(), Tone::Note),
        Applied::CliDesktopSet(on) => (t(if on { Key::SaidCliDesktopOn } else { Key::SaidCliDesktopOff }).to_string(), Tone::Note),
        Applied::CliAloneSet(Some(expires)) => (fill1(Key::SaidCliAloneOn, &cli_expiry_said(expires, crate::when::zone())), Tone::Note),
        Applied::CliAloneSet(None) => (t(Key::SaidCliAloneOff).to_string(), Tone::Note),
        Applied::SendAsked { count } => {
            (fill1(Key::SaidSendAsked, &count.to_string()), Tone::Alert)
        }
        Applied::Booked { on, .. } => (t(if on { Key::SaidBookedOn } else { Key::SaidBookedOff }).to_string(), Tone::Note),
        Applied::Trouble(f) => {
            return crate::watchx::is_network(&f).then(|| fault(ctx.shell, &f, false));
        }
    };
    if said.is_empty() {
        return None;
    }
    let offline = matches!(a, Applied::Recorded { .. } | Applied::Queued { .. }) && ctx.shell.status.is_some();
    Some(if offline {
        Line::full(said, t(Key::OfflineCheckFirst), "", tone)
    } else if next_of(a) == Some(crate::action::Next::Wait) && !ctx.quiet_wait {
        Line::full(said, t(Key::QueueWaitNext), "", tone)
    } else if let Some(w) = &ctx.landing {
        Line::full(said, w, "", tone)
    } else {
        Line::plain(said, tone)
    })
}

pub fn send_failed(done: &Done) -> Option<Fault> {
    match done {
        Done::Anchored { tx, state, .. } if crate::action::receipt_failed(state) => Some(Fault::known(Known::SendFailed, tx.clone())),
        _ => None,
    }
}

pub fn landed(done: &Done, ctx: &Ctx<'_>) -> Option<Line> {
    let seen = Seen { shell: ctx.shell };
    let (said, tone) = match done.clone() {
        Done::Check(r) => (if r.missing.is_empty() { t(Key::SaidSelfCheck).to_string() } else { r.outcome() }, if r.missing.is_empty() { Tone::Note } else { Tone::Bad }),
        Done::Archive { bytes, items, .. } => (fill2(Key::SaidMeasured, &size_say(bytes), &items.to_string()), Tone::Note),
        Done::Chain { gas_wei, .. } => match gas_wei {
            Some(w) => (fill1(Key::SaidChain, &seen.write_gas_words(&eth_held(w))), Tone::Note),
            None => (t(Key::SaidChainNone).to_string(), Tone::Bad),
        },
        Done::Reconciled { label, complete, .. } => (fill1(Key::SaidReconciled, &label_human(&label)), if complete { Tone::Note } else { Tone::Bad }),
        Done::Audited { label, complete, entries, .. } => {
            let (words, fine) = seen.own_audit_said(&label);
            (fill2(Key::SaidAudited, &words, &entries.to_string()), if complete || fine { Tone::Note } else { Tone::Bad })
        }
        Done::Ledger { rows, strays, .. } => (fill2(Key::SaidLedger, &rows.len().to_string(), &strays.to_string()), if strays == 0 { Tone::Note } else { Tone::Bad }),
        Done::Kit { bare, .. } if !bare.is_empty() => {
            let mut rest = done.clone();
            if let Done::Kit { bare, .. } = &mut rest {
                bare.clear();
            }
            let said = landed(&rest, ctx).map(|l| l.text).unwrap_or_default();
            (format!("{said} \u{b7} {}", seen.bare_said(&bare).unwrap_or_default()), Tone::Bad)
        }
        Done::Kit { path, left_out, unreadable, withdrawn, .. } if !withdrawn.is_empty() => (
            crate::lang::filln(Key::SaidKitLeftOutDeleted, &[&folder_of(&path), &withdrawn.len().to_string(), &left_out.len().to_string(), &unreadable.len().to_string()]),
            Tone::Bad,
        ),
        Done::Kit { path, left_out, unreadable, .. } if !left_out.is_empty() || !unreadable.is_empty() => (
            crate::lang::filln(Key::SaidKitLeftOut, &[&folder_of(&path), &left_out.len().to_string(), &unreadable.len().to_string()]),
            Tone::Bad,
        ),
        Done::Kit { facts, .. } if facts.one_time.is_some() => (t(Key::SaidKitAddressed).to_string(), Tone::Note),
        Done::Kit { path, .. } => (fill1(Key::SaidKit, &folder_of(&path)), Tone::Note),
        Done::Keystore(crate::task::Keystore::BackedUp { path, .. }) => (fill1(Key::SaidKeyBackedUp, &width::file_name(&path)), Tone::Note),
        Done::BackupMade { path, .. } => (fill1(Key::SaidBackupMade, &width::file_name(&path)), Tone::Note),
        Done::BackupSeen { .. } | Done::Unbacked(_) => return None,
        Done::Vault(_) => return None,
        Done::Path(_) => return None,
        Done::Others(_) => return None,
        Done::CliPath(zikaron_os::cli_path::State::On) => (t(Key::SaidCliPathOn).to_string(), Tone::Note),
        Done::CliPath(zikaron_os::cli_path::State::Off) => (t(Key::SaidCliPathOff).to_string(), Tone::Note),
        Done::CliPath(_) => return None,
        Done::Gas { .. } | Done::Took { .. } | Done::Hashed { .. } | Done::Copied { .. } | Done::Seated(_) => return None,
        Done::Extracted { landed, .. } => (fill1(Key::SaidExtracted, &landed.names.len().to_string()), Tone::Note),
        Done::Cleaned { done: false, .. } => return None,
        Done::Cleaned { plan, .. } => (crate::lang::filln(Key::SaidCleaned, &[&plan.remove.len().to_string(), &plan.keep.len().to_string()]), Tone::Note),
        Done::GatePassed { .. } | Done::Issued { .. } | Done::Withdrew { .. } | Done::FaceCleared { .. } => return None,
        Done::Vetted(_) | Done::Peeked(_) | Done::Looked(_) | Done::Regained { .. } | Done::Kept(_) | Done::Updated(_) => return None,
        Done::Rotation { .. } | Done::RotateVetted { .. } | Done::UpgradeCost { .. } => return None,
        Done::Bridged(b) => (fill2(Key::SaidBridged, &seen.gas_words(Some(b.from), &crate::bridge::eth_text(b.amount)), &crate::readnets::chain_name(b.to, ctx.shell.settings.chain(b.to).and_then(|c| c.name.as_deref()))), Tone::Note),
        Done::ChainTime(_) => return None,
        Done::Persona(..) | Done::FaceBooks(_) | Done::RerootFee(_) | Done::FaceJoined(_) | Done::Behind { .. } => return None,
        Done::ChainChecked { .. } | Done::ChainRead { .. } | Done::ChainsRead(_) | Done::ChainGas { .. } | Done::TestChain { .. } | Done::BridgeTried(_) | Done::Bridges { .. } | Done::ChainsGas { .. } | Done::FileDigests { .. } => return None,
        Done::Book { anchors, entries, .. } => (fill2(Key::SaidBook, &anchors.to_string(), &entries.to_string()), if entries == 0 { Tone::Bad } else { Tone::Note }),
        Done::Grants { rows, .. } => (fill1(Key::SaidGrants, &rows.len().to_string()), Tone::Note),
        Done::Diligence(r) => (diligence_said(&r), if r.double_sold() { Tone::Bad } else { Tone::Note }),
        Done::Verified(v) if v.mismatches.is_empty() && v.review.is_err() => (t(Key::SaidVerifiedUncompared).to_string(), Tone::Note),
        Done::Verified(v) => (fill1(Key::SaidVerifiedWork, &v.mismatches.len().to_string()), if v.mismatches.is_empty() { Tone::Note } else { Tone::Bad }),
        Done::Delivery(d) => (
            fill1(Key::SaidDelivery, t(if d.matched() { Key::DeliveryMatch } else { Key::DeliveryMismatch })),
            if d.matched() { Tone::Note } else { Tone::Bad },
        ),
        Done::Reviewed { cards, .. } => (
            fill1(Key::SaidReviewed, &cards.len().to_string()),
            if cards.iter().any(|x| x.verdict == zikaron_kit::tokens::CheckVerdict::Fail.as_str()) { Tone::Bad } else { Tone::Note },
        ),
        Done::Held { .. } => return None,
        Done::Published { read, .. } => {
            if read.complete() {
                (format!("{} · {}", t(Key::PublishOk), fill1(Key::PublishOkSay, &read.total.to_string())), Tone::Note)
            } else {
                (format!("{} · {}", t(Key::PublishPartial), fill2(Key::PublishPartialSay, &read.missing.len().to_string(), &read.differ.len().to_string())), Tone::Bad)
            }
        }
        Done::Badge(b) => (fill2(Key::SaidBadge, &folder_of(&b.txt.display().to_string()), &b.hops.to_string()), Tone::Note),
        Done::FetchConflict { .. } => return None,
        Done::TailChecked { .. } => return None,
        Done::FetchedAside { fetched, .. } => {
            let said = match *fetched {
                Done::Fetched { entries, tail: crate::restorex::Tail::Pass { anchors }, .. } => fill2(Key::SaidFetched, &entries.to_string(), &anchors.to_string()),
                Done::Fetched { entries, tail: crate::restorex::Tail::NewerElsewhere { missing, .. }, .. } => fill2(Key::SaidFetchedNewer, &entries.to_string(), &missing.to_string()),
                _ => String::new(),
            };
            return Some(Line { keys: vec![(t(Key::NavLook).to_string(), Press::OldData)], ..Line::full(said, t(Key::KeptAsOld), "", Tone::Note) });
        }
        Done::Fetched { entries, tail, .. } => match tail {
            crate::restorex::Tail::Pass { anchors } => (fill2(Key::SaidFetched, &entries.to_string(), &anchors.to_string()), Tone::Note),
            crate::restorex::Tail::NewerElsewhere { missing, .. } => (fill2(Key::SaidFetchedNewer, &entries.to_string(), &missing.to_string()), Tone::Bad),
        },
        Done::Checked(x) => (
            fill1(Key::SaidChecked, if x.undecided.is_empty() { verdict_human(&x.judged.verdict) } else { t(Key::CheckUndecided) }),
            if x.judged.verdict == zikaron_kit::tokens::CheckVerdict::Fail.as_str() { Tone::Bad } else { Tone::Note },
        ),
        Done::Submitted { .. } => return None,
        Done::Anchored { ref state, .. } if crate::action::receipt_failed(state) => return send_failed(done).map(|f| fault(ctx.shell, &f, false)),
        Done::Anchored { voided: true, .. } => return None,
        Done::Anchored { sent, confirmed, .. } => {
            if confirmed {
                (fill1(Key::SaidSent, &sent.to_string()), Tone::Note)
            } else {
                (fill1(Key::SaidSubmitted, &sent.to_string()), Tone::Note)
            }
        }
    };
    Some(Line::full(said, ctx.landing.clone().unwrap_or_default(), "", tone))
}

pub fn landed_ill(f: &Fault) -> bool {
    crate::watchx::is_network(f) && f.then_key() != Some(Key::ExitRetryLater)
}

pub fn import_face(f: &Fault, importing: bool) -> Option<(&'static str, &'static str)> {
    let not_a_file = f.which() == Some(Known::FileMissing);
    (importing && not_a_file).then(|| (t(Key::V2ImportUnreadable), t(Key::V2ImportUnreadableNext)))
}

pub fn fault(shell: &Shell, f: &Fault, importing: bool) -> Line {
    let seen = Seen { shell };
    let (what, mut next) = match import_face(f, importing) {
        Some((what, next)) => (what.to_string(), next.to_string()),
        None => (f.human().to_string(), f.next()),
    };
    if f.which() == Some(Known::Locked) && shell.vault.absent() {
        next = t(Key::FaultNextNoPinYet).to_string();
    }
    let mut keys: Vec<(String, Press)> = Vec::new();
    if f.which() == Some(Known::InsufficientFunds) {
        let named = crate::action::funds_key(f.tail());
        let short = named.or(shell.anchor);
        match crate::action::funds_of(f.tail()) {
            Some((need, have)) => next = fill2(Key::FundsNeedHave, &seen.basis_fee_words(need), &seen.basis_gas_words(&eth_held(have))),
            None if named.is_some() && named != shell.anchor => next.clear(),
            None => {}
        }
        keys.extend(short.map(|a| (t(Key::IdDoCopy).to_string(), Press::Copy(a.hex()))));
    }
    if f.which() == Some(Known::CliWriting) {
        keys = vec![(t(Key::CliWritingGo).to_string(), Press::CliSwitches)];
    }
    Line { keys, ..Line::full(what, next, f.shown(), Voice::Bad) }
}

pub fn quiet(f: &Fault, shut: bool) -> bool {
    let locked = f.which() == Some(Known::Locked);
    let pin = matches!(f.which(), Some(Known::PinWrong));
    let exit_unread = f.then_key() == Some(Key::ExitRetryLater);
    (crate::watchx::is_network(f) && !exit_unread) || (shut && (locked || pin))
}

pub fn withdrawn(landed: &[crate::task::Outcome]) -> Option<Line> {
    landed.iter().any(|o| !o.stale && matches!(o.result, Ok(Done::Rotation { withdrawn: true, .. }))).then(|| Line::plain(t(Key::SaidDeclarationWithdrawn), Voice::Note))
}

pub enum Synced {
    Fault(Fault),
    Line(Line),
}

pub fn synced(shell: &Shell, results: Vec<Result<Done, Fault>>) -> (Synced, bool) {
    let seen = Seen { shell };
    let mut parts: Vec<String> = Vec::new();
    let mut bad: Option<crate::fault::Fault> = None;
    let mut failed = false;
    for r in results {
        match r {
            Ok(Done::Chain { gas_wei: Some(w), .. }) => parts.push(fill1(Key::SaidChain, &seen.write_gas_words(&eth_held(w)))),
            Ok(Done::Chain { gas_wei: None, .. }) => {
                failed = true;
                parts.push(t(Key::SaidChainNone).to_string());
            }
            Ok(Done::Audited { label, complete, entries, .. }) => {
                let (words, fine) = seen.own_audit_said(&label);
                failed |= !complete && !fine;
                parts.push(fill2(Key::SaidAudited, &words, &entries.to_string()));
            }
            Ok(Done::Reviewed { cards, .. }) => parts.push(fill1(Key::SaidReviewed, &cards.len().to_string())),
            Ok(_) => {}
            Err(f) => {
                failed = true;
                bad = Some(f);
            }
        }
    }
    match bad {
        Some(f) => (Synced::Fault(f), false),
        None => (Synced::Line(Line::plain(parts.join(" \u{b7} "), if failed { Voice::Bad } else { Voice::Note })), !failed),
    }
}

pub fn no_nodes() -> Line {
    Line::plain(t(Key::NavNoNodes), Voice::Bad)
}

pub fn in_flight(word: Key) -> Line {
    Line::plain(fill1(Key::SaidInFlight, t(word)), Voice::Bad)
}

pub fn alarms(shell: &mut Shell) -> Vec<String> {
    std::mem::take(&mut shell.rung)
        .into_iter()
        .map(|a| match a.kind {
            crate::sentinelx::Kind::Revoked => fill1(Key::SaidAlarm, t(Key::AlarmRevoked)),
            crate::sentinelx::Kind::Handed => fill1(Key::SaidAlarm, t(Key::AlarmHandedPlain)),
        })
        .collect()
}

pub fn notices(shell: &mut Shell) -> Vec<String> {
    let fresh = std::mem::take(&mut shell.fresh);
    let seen = Seen { shell };
    fresh
        .into_iter()
        .map(|n| match super::words::subject_said(n.item) {
            true => fill2(Key::SaidNotice, t(super::words::item_key(n.item)), &seen.entry_say(&n.subject)),
            false => fill1(Key::SaidAlarm, t(super::words::item_key(n.item))),
        })
        .collect()
}

pub fn rang(rung: &[String]) -> Option<Line> {
    let first = rung.first()?;
    let more = if rung.len() > 1 { fill1(Key::SaidMoreAlerts, &(rung.len() - 1).to_string()) } else { String::new() };
    Some(Line::full(first.clone(), more, "", Voice::Alert))
}

pub fn moved_from(was: &std::path::Path) -> Line {
    Line::plain(fill1(Key::MachineMovedFrom, &was.display().to_string()), Voice::Note)
}

pub fn bridge_arrived(shell: &Shell, to: u64) -> Line {
    Line::plain(fill1(Key::SaidBridgeArrived, &Seen { shell }.chain_label(to)), Voice::Note)
}

pub fn update_notice(say: crate::update::Say) -> Line {
    use crate::update::{shown, Say};
    let name = t(Key::AppName);
    let (text, word, press) = match say {
        Say::CanUpdate(v) => (fill2(Key::UpdateToastCan, name, &shown(v)), Key::UpdateFetchGo, Press::UpdateFetch),
        Say::Ready(v) => (fill2(Key::UpdateToastReady, name, &shown(v)), Key::UpdateInstall, Press::UpdateOpen),
        Say::Summed(v) => (fill2(Key::UpdateToastSummed, name, &shown(v)), Key::UpdateInstall, Press::UpdateOpen),
    };
    Line { keys: vec![(t(word).to_string(), press)], stays: true, ..Line::plain(text, Voice::Note) }
}

pub fn task_key(k: crate::task::Kind) -> Key {
    use crate::task::Kind;
    match k {
        Kind::SelfCheck => Key::TaskSelfCheck,
        Kind::Archive => Key::TaskArchive,
        Kind::Chain => Key::TaskChain,
        Kind::ChainTime => Key::TaskChainTime,
        Kind::Rotate => Key::TaskRotate,
        Kind::Reconcile => Key::TaskReconcile,
        Kind::Audit => Key::TaskAudit,
        Kind::Ledger => Key::TaskLedger,
        Kind::Anchor => Key::TaskAnchor,
        Kind::Kit => Key::TaskKit,
        Kind::Grants => Key::TaskGrants,
        Kind::Book => Key::TaskBook,
        Kind::Diligence => Key::TaskDiligence,
        Kind::Verify => Key::TaskVerify,
        Kind::Delivery => Key::TaskDelivery,
        Kind::Review => Key::TaskReview,
        Kind::Held => Key::TaskHeld,
        Kind::Badge => Key::TaskBadge,
        Kind::Check => Key::TaskCheck,
        Kind::Keystore => Key::TaskKeystore,
        Kind::Vault => Key::TaskVault,
        Kind::Publish => Key::DoCheckPublished,
        Kind::Fetch => Key::DoFetchLedger,
        Kind::Vet => Key::TaskVet,
        Kind::Fingerprint => Key::TaskFingerprint,
        Kind::Peek => Key::TaskPeek,
        Kind::Gate => Key::TaskGate,
        Kind::Backup => Key::WizBackupTitle,
        Kind::ChainCheck => Key::TaskChainCheck,
        Kind::ChainReads => Key::TaskChainReads,
        Kind::ChainGas => Key::TaskChainGas,
        Kind::TestChains => Key::TaskTestChains,
        Kind::BridgeTrial => Key::TaskBridgeTrial,
        Kind::BridgeSend => Key::TaskBridgeSend,
        Kind::BridgeRead => Key::TaskBridgeRead,
        Kind::Gas => Key::U3GasEstimate,
        Kind::Take => Key::TaskTake,
        Kind::Record => Key::TaskRecord,
        Kind::Migrate => Key::TaskMigrate,
        Kind::Path => Key::TaskPath,
        Kind::CliPath => Key::TaskCliPath,
        Kind::Seat => Key::TaskSeat,
        Kind::Extract => Key::DoExtract,
        Kind::CleanList => Key::TaskCleanList,
        Kind::Clean => Key::CleanTitle,
        Kind::Persona => Key::TaskPersona,
        Kind::FaceBooks => Key::TaskFaceBooks,
        Kind::RerootFee => Key::TaskRerootFee,
        Kind::FaceJoined => Key::TaskFaceJoined,
        Kind::Behind => Key::TaskBehind,
        Kind::Look => Key::TaskLook,
        Kind::Regain => Key::TaskRegain,
        Kind::Keep => Key::TaskKeep,
        Kind::UpdateCheck => Key::TaskUpdateCheck,
        Kind::UpdateFetch => Key::TaskUpdateFetch,
    }
}

pub fn task_long(k: crate::task::Kind) -> bool {
    use crate::task::Kind;
    !matches!(k, Kind::Ledger | Kind::Grants | Kind::Held | Kind::Vet | Kind::Fingerprint | Kind::Peek | Kind::Vault | Kind::Look | Kind::Regain | Kind::Keep | Kind::UpdateCheck)
}

pub fn action_word(a: &Action) -> Option<Key> {
    use crate::action::RotateStep as R;
    Some(match a {
        Action::SelfCheck => Key::DoSelfCheck,
        Action::CheckUpdate => Key::UpdateCheckGo,
        Action::FetchUpdate => Key::UpdateFetchGo,
        Action::OpenUpdate => Key::UpdateInstall,
        Action::Measure => Key::TaskArchive,
        Action::SwitchRole { to: crate::roles::Role::Author } => Key::ActToAuthor,
        Action::SwitchRole { to: crate::roles::Role::Grantee } => Key::ActToGrantee,
        Action::ConfirmIdentity { .. } | Action::MakeIdentity { .. } => Key::WizKeyTitle,
        Action::ImportIdentity { .. } => Key::IdDoImportGo,
        Action::SwitchIdentity { .. } => Key::IdSwitchTitle,
        Action::DeleteIdentity { .. } => Key::IdDoDeleteGo,
        Action::SetPin { .. } => Key::WizPinTitle,
        Action::Unlock { .. } => Key::ActUnlock,
        Action::Reseal { .. } => Key::ActReseal,
        Action::ChangePin { .. } => Key::ChangePinTitle,
        Action::RecoverWords { .. } => Key::ActRecoverWords,
        Action::RecoverKeystore { .. } => Key::PinByFile,
        Action::RevealWords { .. } => Key::IdWordsTitle,
        Action::BackupKey { .. } => Key::IdDoBackupGo,
        Action::SetPrimary { .. } => Key::PrimaryTitle,
        Action::ExportBackup { .. } => Key::ActExportBackup,
        Action::PeekBackup { .. } => Key::ActPeekBackup,
        Action::RestoreBackup { .. } => Key::ActRestoreBackup,
        Action::MigrateHome { .. } => Key::TaskMigrate,
        Action::ExportMirror { .. } => Key::DoExportMirrorGo,
        Action::Reconcile => Key::TaskReconcile,
        Action::ReadChain => Key::ActReadGas,
        Action::ReadChainTime => Key::TaskChainTime,
        Action::ReadLedger => Key::TaskLedger,
        Action::Audit => Key::StageCheckLedger,
        Action::TakeContent { .. } | Action::TakeDropped { .. } => Key::TaskTake,
        Action::RecordWork { .. } => Key::TaskRecord,
        Action::EstimateGas { .. } => Key::ActEstimateGas,
        Action::SendBatch { .. } => Key::TaskAnchor,
        Action::BumpFee { .. } => Key::ActBumpFee,
        Action::ExportKit { .. } => Key::U3UseForKit,
        Action::VetAttachments { .. } => Key::TaskVet,
        Action::Peek { .. } => Key::TaskPeek,
        Action::DraftGrant { .. } => Key::U3GrantKey,
        Action::ReadGrants => Key::TaskGrants,
        Action::Revoke { .. } => Key::PageRevoke,
        Action::MigrateGrants => Key::ActMigrateGrants,
        Action::UpgradeCost => Key::ActUpgradeCost,
        Action::Rotate { step: R::Look } => Key::ActRotLook,
        Action::Rotate { step: R::Vet { .. } } => Key::ActRotVet,
        Action::Rotate { step: R::Declare { .. } } => Key::ActRotDeclare,
        Action::Rotate { step: R::Accede { .. } } => Key::RotAccede,
        Action::Rotate { step: R::Withdraw { .. } | R::Cancel } => Key::RotWithdraw,
        Action::Rotate { step: R::Sweep { .. } } => Key::ActRotSweep,
        Action::Rotate { step: R::Enroll { .. } } => Key::PsEnter,
        Action::Rotate { step: R::Hand { .. } | R::Begin { .. } | R::Write | R::Leave { .. } | R::SweepTo { .. } } => return None,
        Action::ReadBook { .. } | Action::ReadOther { diligence: false, .. } => Key::TaskBook,
        Action::Diligence { .. } | Action::ReadOther { diligence: true, .. } => Key::TaskDiligence,
        Action::VerifyWork { .. } => Key::TaskVerify,
        Action::SeeFile { .. } => Key::TaskFingerprint,
        Action::ExtractOriginals { .. } => Key::DoExtract,
        Action::CleanExports { yes } if yes.trim().is_empty() => Key::TaskCleanList,
        Action::CleanExports { .. } => Key::CleanTitle,
        Action::CheckDelivery { .. } => Key::TaskDelivery,
        Action::CheckPayload { .. } => Key::V2TabCheckGrant,
        Action::AuditCheck | Action::AuditOthers => Key::TaskBehind,
        Action::ReviewVault => Key::TaskReview,
        Action::ListHeld => Key::TaskHeld,
        Action::ExportBadge { .. } => Key::TaskBadge,
        Action::ExportGrantFile { .. } => Key::V2ExportGrantFile,
        Action::CheckPublished { .. } => Key::DoCheckPublished,
        Action::FetchLedger { .. } => Key::DoFetchLedger,
        Action::FetchAside { .. } => Key::ActFetchAside,
        Action::CheckTail { .. } => Key::TaskCheckTail,
        Action::AddChain { .. } => Key::ChainAddNetwork,
        Action::ChooseChain { .. } => Key::ActChooseChain,
        Action::CheckChain { .. } => Key::TaskChainCheck,
        Action::ReadChains => Key::TaskChainReads,
        Action::ReadChainGas => Key::TaskChainGas,
        Action::Bridge { estimate: true, .. } => Key::TaskBridgeTrial,
        Action::Bridge { .. } => Key::TaskBridgeSend,
        Action::ReadBridges { .. } => Key::TaskBridgeRead,
        Action::SetCliPath { on: true } => Key::TaskCliPath,
        Action::SetCliPath { on: false } => Key::ActCliPathOff,
        Action::SetCliAlone { .. } => Key::ActCliAlone,
        Action::FaceReread => Key::ActFaceReread,
        Action::FaceHome { .. } => Key::ActFaceHome,
        Action::FaceKey { .. } => Key::ActFaceKey,
        Action::FaceReseat { .. } => Key::PsReseat,
        Action::FaceConsent { .. } => Key::ActFaceConsent,
        Action::CliPassAdd { .. } => Key::CliPassAddGo,
        Action::FaceBooks => Key::TaskFaceBooks,
        Action::FaceRerootMake { .. } => Key::ActRerootMake,
        Action::FaceRerootFee { go: false } => Key::ActRerootEstimate,
        Action::FaceRerootFee { go: true } => Key::ActRerootSend,
        Action::FaceJoined { .. } => Key::TaskFaceJoined,
        Action::Show(_)
        | Action::Quit
        | Action::ReadIdentities
        | Action::NewIdentity
        | Action::DropFresh
        | Action::NameIdentity { .. }
        | Action::ResetEmptyKeybox
        | Action::SetMachineAside
        | Action::Lock
        | Action::HideWords
        | Action::SetAutoLock { .. }
        | Action::Resume
        | Action::CatchUp
        | Action::ChooseNetwork { .. }
        | Action::OpenHome { .. }
        | Action::ChangeHome { .. }
        | Action::SetCap { .. }
        | Action::RecheckAll
        | Action::SetEndpoints { .. }
        | Action::SetLogAsks { .. }
        | Action::Genesis { .. }
        | Action::Adopt { .. }
        | Action::OpenEntry { .. }
        | Action::Annotate { .. }
        | Action::Retract { .. }
        | Action::MoveChain { .. }
        | Action::SetAuditEvery { .. }
        | Action::SetAutoAnchor { .. }
        | Action::SetHideLocalDeletions { .. }
        | Action::SetShowReleased { .. }
        | Action::RegisterRepo { .. }
        | Action::SetKitLink { .. }
        | Action::DropKitCopy { .. }
        | Action::CheckRepo
        | Action::PickKit { .. }
        | Action::QueueEntry { .. }
        | Action::CheckClash { .. }
        | Action::ReadStory { .. }
        | Action::Upgrade
        | Action::RememberAddress { .. }
        | Action::ForgetAddress { .. }
        | Action::SaveSnapshot { .. }
        | Action::ImportGrant { .. }
        | Action::ImportGrantDir { .. }
        | Action::SetUpstream { .. }
        | Action::NoteHeld { .. }
        | Action::SetReviewEvery { .. }
        | Action::SetLang { .. }
        | Action::SetZone { .. }
        | Action::SetAppearance { .. }
        | Action::CopyGrantCode { .. }
        | Action::SetPublish { .. }
        | Action::ViewOldData { .. }
        | Action::LeaveOldData
        | Action::TakeWriter
        | Action::RemoveChain { .. }
        | Action::ListChains
        | Action::ListKits
        | Action::ReadCliPath
        | Action::SetCliAnchor { .. }
        | Action::SetCliDesktop { .. }
        | Action::SetUpdateCheck { .. }
        | Action::SetUpdateFetch { .. }
        | Action::SetUpdateSmall { .. }
        | Action::CancelUpdate
        | Action::CliAloneOff
        | Action::SendAsked { .. }
        | Action::SetProxy { .. }
        | Action::SetRestMode { .. }
        | Action::AddRest { .. }
        | Action::RemoveRest { .. }
        | Action::AddLogIndex { .. }
        | Action::RemoveLogIndex { .. }
        | Action::FaceAccount { .. }
        | Action::FaceName { .. }
        | Action::FaceRelease { .. }
        | Action::CliPassDrop { .. }
        | Action::FaceReroot { .. }
        | Action::FaceOrigin { .. } => return None,
    })
}

pub fn done_is_bad(d: &Done) -> bool {
    match d {
        Done::Verified(v) => !v.mismatches.is_empty(),
        Done::Delivery(d) => !d.matched(),
        Done::Checked(x) => x.judged.verdict == zikaron_kit::tokens::CheckVerdict::Fail.as_str(),
        Done::Diligence(r) => r.double_sold(),
        Done::Published { read, .. } => !read.complete(),
        Done::Chain { gas_wei: None, .. } => true,
        Done::Kit { left_out, unreadable, withdrawn, bare, .. } => !left_out.is_empty() || !unreadable.is_empty() || !withdrawn.is_empty() || !bare.is_empty(),
        _ => false,
    }
}

pub fn folder_of(path: &str) -> String {
    std::path::Path::new(path).parent().map(|d| width::file_name(&d.display().to_string())).unwrap_or_default()
}

pub fn grant_file_said(path: &str) -> String {
    fill2(Key::SaidGrantFile, &width::file_name(path), &folder_of(path))
}

pub fn backup_content(s: &crate::backup::Summary) -> String {
    crate::lang::filln(Key::BackupContent, &[&s.identities.to_string(), &s.entries.to_string(), &s.records.to_string()])
}

pub fn held_said(added: usize, renewed: usize, refused: usize) -> String {
    let (a, n, r) = (added.to_string(), renewed.to_string(), refused.to_string());
    match (renewed, refused) {
        (0, 0) => fill1(Key::SaidHeldPlain, &a),
        (_, 0) if added == 0 => fill1(Key::SaidHeldRenewedN, &n),
        (_, 0) => fill2(Key::SaidHeldAndRenewed, &a, &n),
        (0, _) => fill2(Key::SaidHeldPartly, &a, &r),
        _ => fill3(Key::SaidHeldRenewedPartly, &a, &n, &r),
    }
}

pub fn diligence_said(r: &crate::diligx::Read) -> String {
    said_of_reading(&r.label, r.anchors, r.entries, r.grants.len())
}

fn said_of_reading(label: &str, anchors: usize, entries: usize, grants: usize) -> String {
    if label.is_empty() {
        return fill2(Key::SaidDiligenceRead, &entries.to_string(), &grants.to_string());
    }
    fill2(Key::SaidDiligence, &label_human(label), &anchors.to_string())
}

pub fn cli_expiry_said(expires: Option<u64>, zone: crate::when::Zone) -> String {
    match expires {
        Some(at) => fill1(Key::CliAloneUntil, &crate::when::when_in(zone, at)),
        None => t(Key::CliLastsNever).to_string(),
    }
}

impl Seen<'_> {
    pub fn own_audit_said(&self, label: &str) -> (String, bool) {
        match self.shell.ledger_verdict() {
            Some(crate::shell::Verdict::HandedOn(_)) => (t(Key::V2HandedOn).to_string(), true),
            _ if label == zikaron::v2::tokens::Label::Complete.as_str() && !crate::own::silent(self.shell).is_empty() => (fill1(Key::NodesSilentOf, &crate::own::silent(self.shell).join(t(Key::ListJoin))), false),
            _ => (label_human(label), false),
        }
    }

    pub fn record_say(&self, id: &str) -> String {
        let seq = self.shell.rows.as_ref().and_then(|(rows, _)| rows.iter().find(|r| r.id.eq_ignore_ascii_case(id)).map(|r| r.seq));
        seq.map_or_else(|| self.entry_say(id), |n| format!("#{n} {}", self.entry_say(id)))
    }

    pub fn kind_word(&self, k: crate::task::Kind) -> Key {
        if k == crate::task::Kind::Fetch && self.shell.fetch_checks_tail {
            Key::TaskCheckTail
        } else {
            task_key(k)
        }
    }

    pub fn entry_say(&self, id: &str) -> String {
        let chain_now = self.shell.chain_now();
        self.shell
            .rows
            .as_ref()
            .and_then(|(rows, _)| rows.iter().find(|r| r.id.eq_ignore_ascii_case(id)).map(|x| human_summary(x, chain_now)))
            .unwrap_or_else(|| crate::ledgerx::short(id))
    }

    pub fn id_name(&self, id: &str) -> String {
        self.shell.identities.as_ref().and_then(|reg| reg.find(id)).map(id_name).unwrap_or_else(|| t(Key::Unnamed).to_string())
    }
}

#[cfg(test)]
mod said_tests {
    use super::*;

    #[test]
    fn a_first_level_read_says_what_it_read_and_an_audit_its_conclusion() {
        let said = said_of_reading("", 0, 2, 1);
        assert_eq!(said, fill2(Key::SaidDiligenceRead, "2", "1"));
        assert!(!said.contains(t(Key::OnlyAnchors)), "{said}");
        assert_eq!(said_of_reading(zikaron::v2::tokens::Label::Complete.as_str(), 3, 2, 1), fill2(Key::SaidDiligence, &label_human(zikaron::v2::tokens::Label::Complete.as_str()), "3"));
    }
}
