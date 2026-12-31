use super::{width, Amount, Mark, PillTone, Seen};
use crate::lang::{fill1, fill2, t, Key};
use crate::task::Done;

pub fn tone_mark(t: crate::checkx::Tone) -> Mark {
    match t {
        crate::checkx::Tone::Green => Mark::Ok,
        crate::checkx::Tone::Amber => Mark::Warn,
        crate::checkx::Tone::Red => Mark::Bad,
        crate::checkx::Tone::Grey => Mark::Todo,
    }
}

pub fn light_mark(l: crate::watchx::Light) -> Mark {
    match l {
        crate::watchx::Light::Ok => Mark::Ok,
        crate::watchx::Light::Warn => Mark::Warn,
        crate::watchx::Light::Bad => Mark::Bad,
        crate::watchx::Light::Unknown => Mark::Todo,
    }
}

pub fn item_key(i: crate::watchx::Item) -> Key {
    use crate::watchx::Item;
    match i {
        Item::Unanchored => Key::ItemUnanchored,
        Item::QueueBacklog => Key::ItemQueueBacklog,
        Item::WindowExpiring => Key::ItemWindowExpiring,
        Item::Backup => Key::WizBackupTitle,
        Item::AuditLabel => Key::ItemAuditLabel,
        Item::HoldingExpiring => Key::ItemHoldingExpiring,
        Item::Revoked => Key::ItemRevoked,
        Item::Handed => Key::ItemHanded,
        Item::UpstreamRed => Key::ItemUpstreamRed,
    }
}

pub fn subject_said(i: crate::watchx::Item) -> bool {
    use crate::watchx::Item;
    match i {
        Item::Unanchored | Item::QueueBacklog | Item::WindowExpiring | Item::HoldingExpiring | Item::Revoked | Item::Handed | Item::UpstreamRed => true,
        Item::Backup | Item::AuditLabel => false,
    }
}

pub fn badge_key(b: crate::grantx::Badge) -> Key {
    match b {
        crate::grantx::Badge::Live => Key::BadgeLive,
        crate::grantx::Badge::Expired => Key::BadgeExpired,
        crate::grantx::Badge::NotYet => Key::BadgeNotYet,
        crate::grantx::Badge::Revoked => Key::BadgeRevoked,
        crate::grantx::Badge::Unnoticed => Key::BadgeUnnoticed,
        crate::grantx::Badge::Unknown => Key::BadgeUnknown,
    }
}

pub fn badge_tone(b: crate::grantx::Badge) -> PillTone {
    match b {
        crate::grantx::Badge::Live => PillTone::Ok,
        crate::grantx::Badge::Expired | crate::grantx::Badge::Unnoticed => PillTone::Warn,
        crate::grantx::Badge::NotYet | crate::grantx::Badge::Revoked | crate::grantx::Badge::Unknown => PillTone::Grey,
    }
}

pub fn head_tail(a: &str) -> String {
    if a.len() <= 12 {
        return a.to_string();
    }
    format!("{}\u{2026}{}", &a[..6], &a[a.len() - 4..])
}

pub fn network_label(name: &str) -> String {
    match crate::deploy::named(name) {
        Some(d) => t(d.label).to_string(),
        None => t(Key::U3Custom).to_string(),
    }
}

pub fn appearance_label(a: &str) -> &'static str {
    match a {
        "dark" => t(Key::AppearanceDark),
        "system" => t(Key::ZoneSystem),
        _ => t(Key::AppearanceLight),
    }
}

pub fn cli_anchor_label(c: crate::machine::CliAnchor) -> Key {
    match c {
        crate::machine::CliAnchor::Send => Key::CliAnchorSend,
        crate::machine::CliAnchor::Queue => Key::CliAnchorQueue,
    }
}

pub fn proxy_label(c: &str) -> String {
    match c {
        crate::machine::proxy::SYSTEM => t(Key::ProxySystem).to_string(),
        crate::machine::proxy::NONE => t(Key::ProxyOff).to_string(),
        other => other.to_string(),
    }
}

pub fn kind_key(k: zikaron_glue::book::Kind) -> Key {
    match k {
        zikaron_glue::book::Kind::Genesis => Key::WizGenesisTitle,
        zikaron_glue::book::Kind::History => Key::KindHistory,
        zikaron_glue::book::Kind::Grant => Key::KindGrant,
        zikaron_glue::book::Kind::Revocation => Key::KindRevocation,
        zikaron_glue::book::Kind::Adoption => Key::KindAdoption,
        zikaron_glue::book::Kind::Succession => Key::KindSuccession,
        zikaron_glue::book::Kind::Migration => Key::KindMigration,
        zikaron_glue::book::Kind::Annotation => Key::KindAnnotation,
        zikaron_glue::book::Kind::Retraction => Key::V2KindRetraction,
        zikaron_glue::book::Kind::Other => Key::KindOther,
        zikaron_glue::book::Kind::Face => Key::KindFace,
    }
}

pub fn lamp_mark(l: crate::ledgerx::Lamp) -> Mark {
    use crate::ledgerx::Lamp;
    match l {
        Lamp::Anchored | Lamp::Remembered => Mark::Ok,
        Lamp::RememberedStale => Mark::Todo,
        Lamp::Included | Lamp::Submitted if receipts_stalled() => Mark::Warn,
        Lamp::Included | Lamp::Submitted => Mark::Busy,
        Lamp::Queued | Lamp::Deleted | Lamp::LocalDeletion | Lamp::ChainUnread | Lamp::Sealed => Mark::Todo,
        Lamp::Landed => Mark::Warn,
        Lamp::Reverted | Lamp::Refused => Mark::Bad,
    }
}

static RECEIPTS_STALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_receipts_stalled(stalled: bool) {
    RECEIPTS_STALLED.store(stalled, std::sync::atomic::Ordering::Relaxed);
}

fn receipts_stalled() -> bool {
    RECEIPTS_STALLED.load(std::sync::atomic::Ordering::Relaxed)
}

static NAMED_BY_CONTENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn name_by_content() {
    NAMED_BY_CONTENT.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub fn unnamed(content: Option<&str>) -> String {
    content.filter(|_| NAMED_BY_CONTENT.load(std::sync::atomic::Ordering::Relaxed)).and_then(zikaron_glue::recordanchor::digest_short).unwrap_or_else(|| t(Key::UnnamedRecord).to_string())
}

pub fn lamp_pill(l: crate::ledgerx::Lamp) -> (PillTone, bool) {
    use crate::ledgerx::Lamp;
    match l {
        Lamp::Anchored | Lamp::Remembered => (PillTone::Ok, false),
        Lamp::RememberedStale => (PillTone::Grey, false),
        Lamp::Submitted if receipts_stalled() => (PillTone::Warn, false),
        Lamp::Submitted => (PillTone::Blue, true),
        Lamp::Included => (PillTone::Blue, false),
        Lamp::Queued => (PillTone::Grey, false),
        Lamp::Landed | Lamp::Deleted | Lamp::LocalDeletion | Lamp::ChainUnread | Lamp::Sealed => (PillTone::Grey, false),
        Lamp::Reverted | Lamp::Refused => (PillTone::Bad, false),
    }
}

pub fn lamp_key(l: crate::ledgerx::Lamp, detail: bool) -> Key {
    use crate::ledgerx::Lamp;
    match l {
        Lamp::Anchored => Key::U3Anchored,
        Lamp::Included => Key::LampIncluded,
        Lamp::Submitted => Key::LampSubmitted,
        Lamp::Queued => Key::ItemUnanchored,
        Lamp::Reverted => Key::LampReverted,
        Lamp::Refused => Key::LampRefused,
        Lamp::Landed => Key::V2StateLanded,
        Lamp::Deleted if detail => Key::LampDeletedDetail,
        Lamp::Deleted => Key::V2Deleted,
        Lamp::LocalDeletion => Key::LampLocalDeletion,
        Lamp::Remembered | Lamp::RememberedStale => Key::LampRemembered,
        Lamp::ChainUnread => Key::U4ChainUnread,
        Lamp::Sealed => Key::LampSealed,
    }
}

pub fn lamp_label(l: crate::ledgerx::Lamp, detail: bool, at: Option<u64>) -> String {
    use crate::ledgerx::Lamp;
    match l {
        Lamp::Remembered | Lamp::RememberedStale if !detail => fill1(Key::LampRememberedShort, &at.map(hm_of).unwrap_or_default()),
        Lamp::Remembered | Lamp::RememberedStale => fill1(Key::LampRemembered, &at.map(hhmm_of).unwrap_or_default()),
        _ => t(lamp_key(l, detail)).to_string(),
    }
}

pub fn hm_of(secs: u64) -> String {
    crate::when::when(secs).chars().skip(11).take(5).collect()
}

pub fn hhmm_of(secs: u64) -> String {
    crate::when::short(secs)
}

pub fn id_seat_key(r: crate::roles::Role) -> Key {
    match r {
        crate::roles::Role::Author => Key::IdSeatAuthor,
        crate::roles::Role::Grantee => Key::IdSeatGrantee,
    }
}

pub fn id_seat_row_key(r: crate::roles::Role) -> Key {
    match r {
        crate::roles::Role::Author => Key::IdSeatRowAuthor,
        crate::roles::Role::Grantee => Key::IdSeatRowGrantee,
    }
}

pub fn id_kind_key(k: crate::identity::Kind) -> Key {
    match k {
        crate::identity::Kind::Words => Key::IdKindWords,
        crate::identity::Kind::Existing => Key::IdKindExisting,
    }
}

pub fn row_face_words(rows: &[crate::ledgerx::Row], r: &crate::ledgerx::Row, today: Option<u64>) -> (String, String) {
    let (k, said, _) = row_face(rows, &crate::retractx::read(rows), r, today);
    (k.to_string(), said)
}

pub fn invalid_key(why: crate::retractx::Invalid) -> Key {
    use crate::retractx::Invalid;
    match why {
        Invalid::Shape => Key::V2InvalidShape,
        Invalid::NotInLedger => Key::V2InvalidNotInLedger,
        Invalid::NotAWork => Key::V2InvalidNotAWork,
        Invalid::Repeated => Key::V2InvalidRepeated,
    }
}

pub fn row_face(rows: &[crate::ledgerx::Row], reading: &crate::retractx::Reading, r: &crate::ledgerx::Row, today: Option<u64>) -> (&'static str, String, bool) {
    if crate::retractx::is_retraction(r) {
        let said = match reading.invalid.get(&r.id) {
            Some((_, why)) => fill1(Key::V2RetractInvalid, t(invalid_key(*why))),
            None => {
                let subject = r.facts.subject.clone().unwrap_or_default();
                let name = rows.iter().find(|x| x.id.eq_ignore_ascii_case(&subject)).map(|x| human_summary(x, today)).unwrap_or_else(|| t(Key::UnnamedRecord).to_string());
                fill1(Key::V2RetractSummary, &name)
            }
        };
        return (t(Key::V2KindRetraction), said, false);
    }
    let struck = r.kind == zikaron_glue::book::Kind::History && reading.is_deleted(&r.id);
    (t(row_kind_key(r)), summary_in(rows, r, today), struck)
}

pub fn summary_in(rows: &[crate::ledgerx::Row], row: &crate::ledgerx::Row, today: Option<u64>) -> String {
    use zikaron_glue::book::Kind as E;
    let f = &row.facts;
    match row.kind {
        E::Grant => {
            let work = f.work.clone().unwrap_or_default();
            let name = rows
                .iter()
                .find(|x| x.kind == E::History && x.work.as_deref().map(|w| w.eq_ignore_ascii_case(&work)).unwrap_or(false))
                .map(|x| human_summary(x, today))
                .unwrap_or_else(|| unnamed(Some(&work)));
            format!("{name} \u{b7} {}", window_short(f.window, today, crate::when::zone()))
        }
        E::Revocation => {
            let subject = f.subject.clone().unwrap_or_default();
            match rows.iter().find(|x| x.id.eq_ignore_ascii_case(&subject)) {
                Some(g) => fill1(Key::SumRevokeGrant, &g.seq.to_string()),
                None => t(Key::PageRevoke).to_string(),
            }
        }
        E::Succession => succession_summary(row),
        _ => human_summary(row, today),
    }
}

pub fn state_mark(s: &str) -> Mark {
    tone_mark(crate::checkx::light_tone(s))
}

pub fn state_human(s: &str) -> &'static str {
    t(match crate::checkx::light_tone(s) {
        crate::checkx::Tone::Green => Key::AuditPass,
        crate::checkx::Tone::Red => Key::U3CheckFail,
        _ => Key::OsOpen,
    })
}

pub fn side_face(side: &crate::checkx::Side) -> (Option<String>, Key, PillTone) {
    match side {
        crate::checkx::Side::NotGiven => (None, Key::OsNotGiven, PillTone::Grey),
        crate::checkx::Side::Compared(d) => {
            let say = Some(width::file_name(&d.path));
            if d.matched() {
                (say, Key::DeliveryMatch, PillTone::Ok)
            } else {
                (say, Key::DeliveryMismatch, PillTone::Bad)
            }
        }
        crate::checkx::Side::Refused(_) => (None, Key::OsUnread, PillTone::Warn),
    }
}

pub fn first_anchor_say(at: Option<u64>) -> String {
    at.map(crate::when::when).unwrap_or_else(|| t(Key::FirstAnchorUnread).to_string())
}

pub fn size_say(n: u64) -> String {
    let one = |x: u64, unit: u64| {
        let tenths = (x * 10 + unit / 2) / unit;
        if tenths % 10 == 0 { (tenths / 10).to_string() } else { format!("{}.{}", tenths / 10, tenths % 10) }
    };
    if n < 1000 {
        fill1(Key::SizeBytes, &n.to_string())
    } else if (n + 500) / 1000 < 1000 {
        fill1(Key::SizeKb, &((n + 500) / 1000).to_string())
    } else if n < 999_950_000 {
        fill1(Key::SizeMb, &one(n, 1_000_000))
    } else {
        fill1(Key::SizeGb, &one(n, 1_000_000_000))
    }
}

pub fn zone_label(z: crate::when::Zone) -> &'static str {
    match z {
        crate::when::Zone::Utc => t(Key::ZoneUtc),
        crate::when::Zone::System => t(Key::ZoneSystem),
    }
}

fn succession_summary(row: &crate::ledgerx::Row) -> String {
    t(if closes(row) { Key::SumClosesOldLedger } else { Key::SumHandedToNewKey }).to_string()
}

pub fn closes(row: &crate::ledgerx::Row) -> bool {
    row.law == zikaron_glue::book::Law::One && row.kind == zikaron_glue::book::Kind::Succession && row.facts.to.as_deref().is_some_and(|to| to.eq_ignore_ascii_case(&row.author))
}

pub fn row_kind_key(row: &crate::ledgerx::Row) -> Key {
    if closes(row) {
        Key::SumMovedToNewLaw
    } else {
        user_kind_key(row.kind)
    }
}

pub fn type_words(row: &crate::ledgerx::Row) -> (Key, Option<String>) {
    if crate::retractx::is_retraction(row) {
        return (Key::V2KindRetraction, None);
    }
    let foreign = (row.kind == zikaron_glue::book::Kind::Other && !row.facts.raw_type.is_empty()).then(|| row.facts.raw_type.clone());
    (row_kind_key(row), foreign)
}

pub fn human_summary(row: &crate::ledgerx::Row, today: Option<u64>) -> String {
    use zikaron_glue::book::Kind as E;
    let f = &row.facts;
    let or_summary = |x: Option<String>| x.unwrap_or_else(|| row.summary.clone());
    match row.kind {
        E::History => f.record_name().unwrap_or_else(|| unnamed(row.work.as_deref())),
        E::Grant => window_short(f.window, today, crate::when::zone()),
        E::Revocation => t(Key::PageRevoke).to_string(),
        E::Adoption => t(Key::KindAdoption).to_string(),
        E::Succession => succession_summary(row),
        E::Annotation | E::Retraction | E::Migration => or_summary(f.note.clone()),
        E::Genesis | E::Other => or_summary(f.note.clone()),
        E::Face => face_summary(f).unwrap_or_else(|| row.summary.clone()),
    }
}

fn face_summary(f: &crate::ledgerx::Facts) -> Option<String> {
    let (shape, a, b) = f.face.as_ref()?;
    Some(match *shape {
        "home" => fill1(Key::FaceSummaryHome, a),
        "account" => crate::lang::filln(Key::FaceSummaryAccount, &[a, b]),
        "key" => crate::lang::filln(Key::FaceSummaryKey, &[&crate::ledgerx::short(a), b]),
        "persona" => t(Key::FaceSummaryPersona).to_string(),
        "release" => t(Key::FaceSummaryRelease).to_string(),
        "reroot" => format!("{} {}", t(Key::PsMovedTo), crate::ledgerx::short(a)),
        "origin" => format!("{} {}", t(Key::PsCameFrom), crate::ledgerx::short(a)),
        _ => return None,
    })
}

pub fn verdict_key(token: &str) -> Option<Key> {
    use zikaron::v2::tokens::Label as L;
    if let Some(l) = L::ALL.iter().find(|l| l.as_str() == token) {
        return Some(match l {
            L::Complete => Key::AuditPass,
            L::Gaps | L::Unproven => Key::U3CheckSomeMissing,
            L::BrokenChain => Key::U3CheckFail,
        });
    }
    use zikaron_kit::tokens::CheckVerdict as V;
    if [V::Green, V::Partial, V::Fail].iter().any(|v| v.as_str() == token) {
        return Some(match crate::checkx::tone(token) {
            crate::checkx::Tone::Green => Key::U3CheckAllPass,
            crate::checkx::Tone::Amber => Key::U3CheckSomeMissing,
            crate::checkx::Tone::Red => Key::U3CheckFail,
            crate::checkx::Tone::Grey => Key::BadgeUnknown,
        });
    }
    None
}

pub fn label_human(label: &str) -> String {
    verdict_key(label).map(|k| t(k).to_string()).unwrap_or_else(|| t(Key::BadgeUnknown).to_string())
}

pub fn verdict_human(verdict: &str) -> &'static str {
    t(verdict_key(verdict).unwrap_or(Key::BadgeUnknown))
}

pub fn window_short(w: Option<(u64, u64)>, now: Option<u64>, zone: crate::when::Zone) -> String {
    let year = |s: u64| crate::when::day_in(zone, s).chars().take(4).collect::<String>();
    let md = |s: u64| crate::when::day_in(zone, s).chars().skip(5).collect::<String>();
    match (w, now) {
        (Some((a, b)), Some(n)) if year(a) == year(n) && year(b) == year(n) => fill2(Key::U3FromTo, &md(a), &md(b)),
        _ => window_long(w, zone),
    }
}

pub fn window_long(w: Option<(u64, u64)>, zone: crate::when::Zone) -> String {
    match w {
        Some((a, b)) => fill2(Key::U3FromTo, &crate::when::day_in(zone, a), &crate::when::day_in(zone, b)),
        None => t(Key::CountdownNoWindow).to_string(),
    }
}

pub fn eth_exact(wei: u128) -> String {
    const WEI: u128 = 1_000_000_000_000_000_000;
    let frac = format!("{:018}", wei % WEI);
    let frac = frac.trim_end_matches('0');
    if frac.is_empty() {
        (wei / WEI).to_string()
    } else {
        format!("{}.{frac}", wei / WEI)
    }
}

pub fn held_amount(wei: u128, say: impl Fn(&str) -> String) -> Amount {
    Amount::new(say(&eth_held(wei)), say(&eth_exact(wei)))
}

pub fn no_amount(words: impl Into<String>) -> Amount {
    let w = words.into();
    Amount::new(w.clone(), w)
}

const ISSUER_CHARS: usize = 13;

pub fn user_kind_key(k: zikaron_glue::book::Kind) -> Key {
    match k {
        zikaron_glue::book::Kind::Genesis => Key::WizGenesisTitle,
        zikaron_glue::book::Kind::History => Key::TagAnchor,
        zikaron_glue::book::Kind::Succession => Key::TagHandover,
        other => kind_key(other),
    }
}

pub fn stage_words(k: crate::task::Kind) -> &'static [Key] {
    use crate::task::Kind;
    match k {
        Kind::Anchor => &[Key::StageSign, Key::StageBroadcast],
        Kind::Check => &[Key::StageParseGrant, Key::StageReadChain, Key::OsSixChecks, Key::StageCompareFile, Key::StageCompareTerms],
        Kind::Verify => &[Key::StageReadKit, Key::StageReadChain, Key::StageCompareEach],
        Kind::Book => &[Key::StageConnect, Key::StageScanBlocks],
        Kind::Diligence => &[Key::StageConnect, Key::StageScanBlocks, Key::StageCheckLedger],
        Kind::Kit => &[Key::StageGather, Key::StageCheckOriginals, Key::StageWriteKit, Key::StageReadChain, Key::StageSeal],
        Kind::Badge => &[Key::StageGrantChain, Key::StageWriteBadge],
        Kind::Review => &[Key::StageReadChain, Key::StageReadUpstream],
        Kind::Reconcile => &[Key::StageCheckLedger],
        Kind::Archive => &[Key::DoMeasure],
        Kind::Publish => &[Key::StageFetchFiles],
        Kind::Backup => &[Key::BackupStageCollect, Key::BackupCipher, Key::SetPen, Key::BackupStageVerify],
        Kind::Chain => &[Key::StageReadChain],
        Kind::ChainTime => &[Key::StageReadChain],
        Kind::Rotate => &[Key::StageReadChain],
        Kind::Gate => &[Key::StageReadChain],
        Kind::ChainCheck => &[Key::StageConnect],
        _ => &[],
    }
}

pub fn matches(query: &str, fields: &[&str]) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || fields.iter().any(|f| f.to_lowercase().contains(&q))
}

pub fn still_needs(items: &[(bool, Key)]) -> String {
    let need: Vec<&str> = items.iter().filter(|(missing, _)| *missing).map(|(_, k)| t(*k)).collect();
    if need.is_empty() {
        String::new()
    } else {
        crate::lang::fill1(Key::GrantStillNeed, &need.join(t(Key::ListJoin)))
    }
}

pub fn eth_cap(wei: u128) -> String {
    eth_digits(wei, true)
}

pub fn eth_held(wei: u128) -> String {
    eth_digits(wei, false)
}

fn eth_digits(wei: u128, up: bool) -> String {
    const WEI_DECIMALS: u32 = 18;
    if wei == 0 {
        return "0".to_string();
    }
    let digits = wei.ilog10() + 1;
    let first = (WEI_DECIMALS + 1).saturating_sub(digits);
    let places = 4.max(first + 2).min(WEI_DECIMALS);
    let step = 10u128.pow(WEI_DECIMALS - places);
    let mut scaled = wei / step;
    if up && wei % step != 0 {
        scaled += 1;
    }
    let scale = 10u128.pow(places);
    let mut frac = format!("{:0width$}", scaled % scale, width = places as usize);
    while frac.len() > 4 && frac.ends_with('0') {
        frac.pop();
    }
    format!("{}.{}", scaled / scale, frac)
}

pub fn with_unit(amount: &str, unit: Option<&str>) -> String {
    match unit {
        Some(unit) => format!("{amount} {unit}"),
        None => amount.to_string(),
    }
}

pub fn id_name(r: &crate::identity::Row) -> String {
    id_name_of(&r.label, crate::roles::Role::ALL.iter().find_map(|s| r.address(*s)))
}

pub fn id_name_of(label: &str, addr: Option<crate::key::Address>) -> String {
    if !label.trim().is_empty() {
        return label.to_string();
    }
    addr.map(|a| super::short(&a.hex())).unwrap_or_else(|| t(Key::Unnamed).to_string())
}

pub fn mismatch_said(m: &crate::verifyx::Mismatch<'_>) -> String {
    use crate::verifyx::Mismatch;
    match m {
        Mismatch::Kit { subject, .. } => fill1(Key::U4KitBad, &width::file_name(subject)),
        Mismatch::Invalid { path, .. } => fill1(Key::U4MismatchInvalid, path),
        Mismatch::Rejected(r) => format!("{} \u{b7} {}", width::file_name(&r.file), r.human()),
        Mismatch::Unanchored(id) => fill1(Key::U4MismatchUnanchored, id),
        Mismatch::WorkAbsent => t(Key::U4MismatchWorkAbsent).to_string(),
        Mismatch::FileAbsent(path) => format!("{} \u{b7} {}", width::file_name(path), t(Key::U4MismatchWorkAbsent)),
    }
}

pub const GAS_UNIT: &str = "ETH";

impl<'a> Seen<'a> {
    pub fn chain_read(&self) -> Result<Option<&'a Done>, &'a crate::fault::Fault> {
        self.shell.chain_reading()
    }
}

pub fn level_key(l: crate::supplyx::Level) -> Key {
    match l {
        crate::supplyx::Level::Local => Key::SourceLocal,
        crate::supplyx::Level::Vault => Key::SourceVault,
        crate::supplyx::Level::Kit => Key::PageKit,
        crate::supplyx::Level::Remote => Key::SetPublish,
    }
}

pub fn gap_words(g: &crate::checkx::Gap) -> String {
    use crate::checkx::Gap;
    match g {
        Gap::NoLedger => t(Key::GapNoLedger).to_string(),
        Gap::LedgerRefused(_) => t(Key::GapLedgerRefused).to_string(),
        Gap::LedgerBehind => t(Key::GapLedgerBehind).to_string(),
        Gap::NoNode => format!("{} \u{b7} {}", t(Key::NoEndpointYet), t(Key::CheckGoSettings)),
        Gap::ChainUnread(_) => t(Key::GapChainUnread).to_string(),
        Gap::NotYetAnchored => t(Key::GapNotYetAnchored).to_string(),
        Gap::NoTime => t(Key::GapNoTime).to_string(),
        Gap::NoticesUnread(w) => w.clone(),
        Gap::Undecided(_) => String::new(),
    }
}

pub fn gap_note(g: &crate::checkx::Gap) -> Key {
    use crate::checkx::Gap;
    match g {
        Gap::NoLedger => Key::NoteNoLedger,
        Gap::LedgerRefused(_) => Key::NoteLedgerRefused,
        Gap::LedgerBehind => Key::NoteLedgerBehind,
        Gap::NoNode => Key::NoteNoNode,
        Gap::ChainUnread(_) => Key::NoteChainUnread,
        Gap::NotYetAnchored => Key::NoteNotYetAnchored,
        Gap::NoTime => Key::NoteNoTime,
        Gap::NoticesUnread(_) => Key::NoticesUnread,
        Gap::Undecided(zikaron_glue::book::Undecided::OldLaw) => Key::NoteOldLaw,
        Gap::Undecided(zikaron_glue::book::Undecided::Continued) => Key::NoteContinued,
    }
}

pub fn exclusive_key(x: crate::termsx::Exclusive) -> Key {
    match x {
        crate::termsx::Exclusive::Signed => Key::ExclusiveSigned,
        crate::termsx::Exclusive::No => Key::ExclusiveNo,
    }
}

pub fn u3_check_name(token: &str) -> Key {
    use zikaron_kit::tokens::Check as K;
    if token == K::BadSig.as_str() {
        Key::U3CkSig
    } else if token == K::BrokenLedger.as_str() {
        Key::U3CkLedger
    } else if token == K::NotInLedger.as_str() {
        Key::U3CkInLedger
    } else if token == K::Unanchored.as_str() {
        Key::U3CkAnchored
    } else if token == K::Expired.as_str() {
        Key::U3CkWindow
    } else if token == K::Revoked.as_str() {
        Key::U3CkNotRevoked
    } else {
        Key::KindOther
    }
}

pub fn fault_out(f: &crate::fault::Fault) -> zikaron::json::Value {
    use super::{obj, s};
    obj(vec![("said", s(f.human())), ("next", s(f.next())), ("raw", s(f.shown()))])
}

impl Seen<'_> {
    pub fn held_issuer_name(&self, grant: &str) -> String {
        let issuer = self.shell.held.as_ref().and_then(|h| h.iter().find(|x| x.id.eq_ignore_ascii_case(grant))).map(|h| h.author.clone()).unwrap_or_default();
        self.issuer_name(&issuer)
    }

    pub fn issuer_name(&self, author: &str) -> String {
        let a = crate::lastread::issuer_form(author);
        if let Some((_, n)) = self.shell.settings.issuer_notes.iter().find(|(x, n)| *x == a && !n.trim().is_empty()) {
            return n.clone();
        }
        if author.trim().is_empty() {
            return t(Key::UnnamedIssuer).to_string();
        }
        width::elide_chars(author.trim(), ISSUER_CHARS)
    }

    pub fn work_label(&self, work: &str) -> String {
        self.shell
            .rows
            .as_ref()
            .and_then(|(rows, _)| {
                rows.iter()
                    .filter(|r| r.kind == zikaron_glue::book::Kind::History)
                    .find(|r| r.work.as_deref().map(|w| w.eq_ignore_ascii_case(work)).unwrap_or(false))
                    .and_then(|r| r.facts.record_name())
            })
            .unwrap_or_else(|| unnamed(Some(work)))
    }

    pub fn recent_addresses(&self) -> Vec<String> {
        let mut v: Vec<String> = self.shell.settings.book.clone();
        if let Some(g) = self.shell.grants.as_ref() {
            for r in g.iter().rev() {
                if !v.iter().any(|x| x.eq_ignore_ascii_case(&r.grantee)) {
                    v.push(r.grantee.clone());
                }
            }
        }
        v
    }

    pub fn write_gas_words(&self, amount: &str) -> String {
        self.gas_words(self.shell.settings.chain_id(), amount)
    }

    pub fn gas_words(&self, chain: Option<u64>, amount: &str) -> String {
        with_unit(amount, self.own_gas_unit(chain))
    }

    pub fn fee_words(&self, chain: Option<u64>, wei: u128) -> String {
        self.gas_words(chain, &eth_cap(wei))
    }

    pub fn basis_fee_words(&self, wei: u128) -> String {
        self.basis_gas_words(&eth_cap(wei))
    }

    pub fn basis_gas_words(&self, amount: &str) -> String {
        let units: Vec<Option<&str>> = self.shell.settings.ground().chains().into_iter().map(|c| self.own_gas_unit(Some(c))).collect();
        let unit = match units.split_first() {
            None => self.own_gas_unit(None),
            Some((first, rest)) if rest.iter().all(|u| u == first) => *first,
            Some(_) => None,
        };
        with_unit(amount, unit)
    }

    pub fn chain_gas_said(&self, chain: u64, payer: &crate::key::Address) -> (Mark, Amount) {
        let held = |w: u128| (if w > 0 { Mark::Ok } else { Mark::Warn }, held_amount(w, |x| self.gas_words(Some(chain), x)));
        if Some(chain) == self.shell.settings.chain_id() {
            return match self.chain_read() {
                Err(f) => (Mark::Bad, no_amount(fill1(Key::SetReadFailedNow, f.human()))),
                Ok(Some(Done::Chain { gas_wei: Some(w), .. })) => held(*w),
                _ => (Mark::Todo, no_amount(t(Key::SetNotRead))),
            };
        }
        match self.shell.chain_gas.of(chain, payer) {
            Some(crate::chainpages::Gas::Held(w)) => held(*w),
            Some(crate::chainpages::Gas::Failed(why)) => (Mark::Bad, no_amount(fill1(Key::SetReadFailedNow, why.spoken()))),
            None => (Mark::Todo, no_amount(t(Key::SetNotRead))),
        }
    }

    pub fn own_gas_payer(&self) -> Option<crate::key::Address> {
        self.shell.anchor
    }

    pub fn own_gas_unit(&self, chain: Option<u64>) -> Option<&'static str> {
        match chain {
            Some(c) => (crate::readnets::known_name(c).is_some() || crate::deploy::KNOWN.iter().any(|d| d.chain_id == c)).then_some(GAS_UNIT),
            None => Some(GAS_UNIT),
        }
    }

    pub fn chain_label(&self, chain: u64) -> String {
        let typed = self.shell.settings.chain(chain).and_then(|c| c.name.clone());
        crate::readnets::chain_name(chain, typed.as_deref())
    }
}

#[cfg(test)]
mod amounts {
    use super::{eth_cap, eth_held};

    const ETH: u128 = 1_000_000_000_000_000_000;
    const GWEI: u128 = 1_000_000_000;

    #[test]
    fn zero_is_zero() {
        assert_eq!(eth_cap(0), "0");
        assert_eq!(eth_held(0), "0");
    }

    #[test]
    fn one_wei_is_not_zero() {
        assert_eq!(eth_cap(1), "0.000000000000000001");
        assert_eq!(eth_held(1), "0.000000000000000001");
    }

    #[test]
    fn exactly_at_the_fourth_decimal() {
        assert_eq!(eth_cap(ETH / 10_000), "0.0001");
        assert_eq!(eth_held(ETH / 10_000), "0.0001");
    }

    #[test]
    fn six_gwei() {
        assert_eq!(eth_cap(6 * GWEI), "0.000000006");
        assert_eq!(eth_held(6 * GWEI), "0.000000006");
    }

    #[test]
    fn small_amounts_keep_three_significant_digits() {
        assert_eq!(eth_cap(94_500_000_000_000), "0.0000945");
        assert_eq!(eth_held(94_500_000_000_000), "0.0000945");
        assert_eq!(eth_cap(420_000_000_000_000), "0.00042");
        assert_eq!(eth_held(420_000_000_000_000), "0.00042");
        assert_eq!(eth_cap(94_512_345_678_901), "0.0000946");
        assert_eq!(eth_held(94_512_345_678_901), "0.0000945");
    }

    #[test]
    fn whole_amounts_keep_four_decimals() {
        assert_eq!(eth_cap(2 * ETH), "2.0000");
        assert_eq!(eth_held(2 * ETH), "2.0000");
        assert_eq!(eth_cap(2 * ETH + 1), "2.0001");
        assert_eq!(eth_held(2 * ETH + 1), "2.0000");
        assert_eq!(eth_held(12_345_678_900_000_000_000), "12.3456");
        assert_eq!(eth_cap(12_345_678_900_000_000_000), "12.3457");
    }

    #[test]
    fn the_top_of_u128() {
        assert_eq!(eth_cap(u128::MAX), "340282366920938463463.3747");
        assert_eq!(eth_held(u128::MAX), "340282366920938463463.3746");
    }

    #[test]
    fn rounding_up_carries_across_places() {
        assert_eq!(eth_cap(99_950_000_000_000), "0.0001");
        assert_eq!(eth_held(99_950_000_000_000), "0.0000999");
        assert_eq!(eth_cap(999_999_999_999_999_999), "1.0000");
        assert_eq!(eth_held(999_999_999_999_999_999), "0.9999");
    }
}

#[cfg(test)]
mod units {
    use super::{eth_cap, with_unit};

    #[test]
    fn an_amount_said_carries_its_unit_where_the_chain_has_one() {
        assert_eq!(with_unit(&eth_cap(30_700_000_000_000), Some("ETH")), "0.0000307 ETH");
        assert_eq!(with_unit(&eth_cap(30_700_000_000_000), None), "0.0000307");
    }
}

#[cfg(test)]
mod names {
    use super::*;

    #[test]
    fn an_unnamed_identity_is_said_by_its_address_cut_short() {
        let (a, b) = (crate::key::Address([0x11; 20]), crate::key::Address([0x22; 20]));
        assert_eq!(id_name_of("bench", Some(a)), "bench");
        assert_eq!(id_name_of("  ", Some(a)), super::super::short(&a.hex()));
        assert_ne!(id_name_of("", Some(a)), id_name_of("", Some(b)), "two unnamed identities told apart");
        assert_eq!(crate::lang::both_of(|| id_name_of("", None)), crate::lang::both_of(|| t(Key::Unnamed)));
    }
}
