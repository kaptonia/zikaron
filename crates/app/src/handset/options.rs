use zikaron::json::Value;

use super::facts::explorer;
use super::{selves, turnover, Hand};
use crate::bridge::{self, Amount};
use crate::chainx::{Checked, FingerprintMiss, NodeKind};
use crate::fault::Known;
use crate::lang::{fill1, t, Key};
use crate::mirror::Mirrored;
use crate::own::Contract;
use crate::shell::Shell;
use crate::shown::words::{appearance_label, eth_held, zone_label};
use crate::shown::{self, b, len, list, n, obj, opt, s, text, Val};
use crate::task::Kind;

pub(super) struct View<'a> {
    pub(super) chain: Option<u64>,
    pub(super) moving: Option<Result<Option<usize>, String>>,
    pub(super) bridge: Option<(u64, u64, &'a str)>,
}

fn local_node(url: &str) -> bool {
    zikaron_net::parse(url).is_some_and(|x| zikaron_net::is_local(&x.host))
}

fn miss_kind(url: &str, why: &FingerprintMiss) -> NodeKind {
    match why {
        FingerprintMiss::NotAddress => NodeKind::BadAddress,
        FingerprintMiss::Trouble(t) => NodeKind::of_trouble(url, t),
        FingerprintMiss::OtherChain(_) => NodeKind::OtherChain,
        FingerprintMiss::NoCode => NodeKind::NoAnswer,
    }
}

fn misses(sh: &Shell, chain: u64) -> Vec<(String, NodeKind)> {
    let mut out: Vec<(String, NodeKind)> = Vec::new();
    let Some((_, reads)) = sh.chain_reads.iter().find(|(c, _)| *c == chain) else { return out };
    for (_, x) in reads {
        if let Checked::Down(all) = x {
            for m in all {
                if !out.iter().any(|(u, _)| *u == m.url) {
                    out.push((m.url.clone(), miss_kind(&m.url, &m.why)));
                }
            }
        }
    }
    out
}

fn two_lines(kinds: &[NodeKind], other_chain: bool) -> (Key, Key) {
    let all = |k: NodeKind| !kinds.is_empty() && kinds.iter().all(|x| *x == k);
    if other_chain || all(NodeKind::OtherChain) {
        return (Key::TokScanChainId, Key::FaultNextWrongChain);
    }
    for (k, said) in [
        (NodeKind::Limited, (Key::FaultWhatRateLimited, Key::FaultNextRateLimited)),
        (NodeKind::Tls, (Key::FaultWhatNodeTls, Key::FaultNextNodeTls)),
        (NodeKind::Unreadable, (Key::FaultWhatAnswerNotJson, Key::FaultNextAnswerNotJson)),
    ] {
        if all(k) {
            return said;
        }
    }
    match kinds.iter().any(|k| !matches!(k, NodeKind::Unreachable | NodeKind::Tls | NodeKind::Timeout | NodeKind::BadAddress)) {
        true => (Key::FaultWhatUnanswered, Key::FaultNextUnanswered),
        false => (Key::FaultWhatUnreachable, Key::FaultNextUnreachable),
    }
}

fn chain_trouble(sh: &Shell, chain: u64, missed: &[(String, NodeKind)]) -> Value {
    let Some((_, reads)) = sh.chain_reads.iter().find(|(c, _)| *c == chain) else { return Value::Null };
    let Some((_, registry)) = reads.iter().find(|(k, _)| *k == Contract::Registry) else { return Value::Null };
    let rows: Vec<String> = missed.iter().map(|(u, k)| format!("{u}: {}", k.said())).collect();
    let (what, next) = match registry {
        Checked::Pass(_) => return Value::Null,
        Checked::Down(_) | Checked::OtherChain(_) => two_lines(&missed.iter().map(|(_, k)| *k).collect::<Vec<_>>(), matches!(registry, Checked::OtherChain(_))),
        x => {
            let word = crate::own::verdict_word(x).unwrap_or_default();
            return obj(vec![("title", s(format!("{}: {word}", t(Key::SetRegistry)))), ("next", s(t(Key::FaultNextWrongChain))), ("detail", s(""))]);
        }
    };
    obj(vec![("title", s(t(what))), ("next", s(t(next))), ("detail", s(rows.join("\n")))])
}

fn chain_out(sh: &Shell, chain: u64) -> Value {
    let seen = shown::seen(sh);
    let missed = misses(sh, chain);
    let nodes = seen.own_chain_nodes(chain);
    let row = sh.settings.chain(chain);
    let reading = sh.tasks.in_flight(Kind::ChainReads) || sh.tasks.in_flight(Kind::ChainCheck);
    let contracts = row.map(|c| Contract::ALL.iter().filter_map(|k| k.at(c).map(|a| (t(k.label()), zikaron::hexfmt::encode(&a)))).collect::<Vec<_>>()).unwrap_or_default();
    obj(vec![
        ("chain", n(chain)),
        ("nodes", list(&nodes, |u| {
            let why = missed.iter().find(|(x, _)| x == u).map(|(_, k)| k.said()).filter(|_| !reading);
            obj(vec![("url", s(u)), ("why", text(why)), ("local", b(local_node(u)))])
        })),
        ("read", b(sh.chain_reads.iter().any(|(c, _)| *c == chain))),
        ("trouble", if reading { Value::Null } else { chain_trouble(sh, chain, &missed) }),
        ("earlier", b(row.is_some_and(|c| c.standing == zikaron_seal::ground::Standing::Earlier))),
        ("test", b(sh.settings.test_mode() && crate::deploy::in_test_set(chain))),
        ("from", opt(row, |c| n(c.from_block))),
        ("contracts", list(contracts, |(name, at)| obj(vec![("title", s(name)), ("said", s(super::setup::with_checksum(&at).unwrap_or(at)))]))),
        ("moves", list(seen.bridge_shown().map(|x| x.on(chain)).unwrap_or_default(), |r| {
            let tx = r.tx();
            obj(vec![
                ("id", s(&r.flow.id)),
                ("amount", s(seen.bridge_amount(r.flow.from, &r.flow.amount))),
                ("to", s(seen.chain_label(r.flow.to))),
                ("began", s(crate::when::when(r.flow.began))),
                ("url", text(explorer(r.flow.from, &tx))),
                ("tx", s(tx)),
            ])
        })),
        ("lanes", b(!zikaron_ethbridge::table::targets(chain).is_empty())),
    ])
}

fn read_fault(sh: &Shell) -> Value {
    let Err(f) = shown::seen(sh).chain_read() else { return Value::Null };
    let does = match f.which() {
        Some(Known::ProxyUnreachable | Known::ProxyCredentialsMissing | Known::ProxyCredentialsRefused) => "proxy",
        Some(Known::ScanRefused) => "asks",
        _ => return Value::Null,
    };
    obj(vec![("title", s(f.human())), ("next", s(f.next())), ("detail", s(f.shown())), ("does", s(does))])
}

fn proxy_out(sh: &Shell) -> Value {
    let saved = sh.machine.proxy.as_deref();
    let kind = |k: zikaron_net::Kind| crate::proxycells::KINDS.iter().find(|(x, _)| *x == k).map_or("", |(_, name)| name);
    match saved {
        None => obj(vec![("mode", s("system"))]),
        Some(x) if x == crate::machine::proxy::SYSTEM => obj(vec![("mode", s("system"))]),
        Some(x) if x == crate::machine::proxy::NONE => obj(vec![("mode", s("none"))]),
        Some(x) => match crate::proxycells::of_saved(x) {
            Some((c, has)) => obj(vec![("mode", s("custom")), ("kind", s(kind(c.kind))), ("host", s(c.host)), ("port", s(c.port)), ("user", s(c.user)), ("hasPass", b(has))]),
            None => obj(vec![("mode", s("custom"))]),
        },
    }
}

fn moving_out(sh: &Shell, chain: u64, carry: &Result<Option<usize>, String>) -> Value {
    let named = |c: Option<&zikaron_seal::ground::Chain>| c.map(|c| crate::readnets::chain_name(c.chain_id, c.name.as_deref()));
    let auditing = sh.tasks.in_flight(Kind::Audit);
    let in_step = !matches!(carry, Ok(Some(_))) || sh.audit_report_in_step().is_some();
    let out = sh.queue.items.iter().any(|q| q.step.in_flight());
    let why = match carry {
        Err(f) => Some(f.clone()),
        Ok(_) if out => Some(t(Key::FaultWhatInFlight).to_string()),
        Ok(_) if !in_step && !auditing => Some(if sh.audit.is_none() { t(Key::FaultWhatNotAudited).to_string() } else { crate::own::behind(sh).human().to_string() }),
        _ => sh.may_write_entries_shown().err().map(|f| f.human().to_string()),
    };
    obj(vec![
        ("from", text(named(sh.settings.write_chain()))),
        ("to", text(named(sh.settings.chain(chain)))),
        ("carry", opt(carry.as_ref().ok().copied().flatten().filter(|x| *x > 0), len)),
        ("busy", b(auditing && !in_step && !out)),
        ("ready", b(why.is_none() && in_step)),
        ("why", text(why)),
    ])
}

fn bridge_out(sh: &Shell, from: u64, to: u64, typed: &str) -> Value {
    let seen = shown::seen(sh);
    let all = typed.trim() == bridge::ALL;
    let asked = match typed.trim() {
        "" => Ok(None),
        x => Amount::of(x).map(Some).map_err(|f| f.human().to_string()),
    };
    let trying = sh.tasks.in_flight(Kind::BridgeTrial);
    let tried = sh.bridge_tried.as_ref().filter(|x| (x.from, x.to) == (from, to) && !trying);
    let same = tried.filter(|x| match &asked {
        Ok(Some(Amount::All)) => true,
        Ok(Some(Amount::Wei(w))) => x.amount == *w,
        _ => false,
    });
    let failed = sh.failed.get(&Kind::BridgeTrial).filter(|_| !trying);
    let lane = zikaron_ethbridge::table::lane(from, to);
    let mins = lane.as_ref().map_or(0, |l| l.expect_secs / 60).to_string();
    let arb = crate::ethbridge::sheet(from, to).iter().any(|r| matches!(r, crate::ethbridge::SheetRow::Arrive { arb: true }));
    let name = |c: u64| seen.chain_label(c);
    let unit = seen.own_gas_unit(Some(from)).unwrap_or_default();
    let sum = same.map(|x| bridge::eth_text(x.amount)).unwrap_or_else(|| typed.trim().to_string());
    obj(vec![
        ("title", s(fill1(Key::BridgeKeyNone, unit).trim())),
        ("label", s(if unit.is_empty() { t(Key::BridgeAmount).to_string() } else { fill1(Key::AmountIn, unit) })),
        ("sum", s(format!("{sum} {unit}").trim())),
        ("from", s(name(from))),
        ("to", s(name(to))),
        ("others", list(zikaron_ethbridge::table::targets(from).into_iter().filter(|c| sh.settings.chain(*c).is_some() && seen.bridge_keys(from).iter().any(|k| k.to == *c && k.open)), |c| obj(vec![("chain", n(c)), ("name", s(name(c)))]))),
        ("have", text(tried.map(|x| fill1(Key::BridgeHave, &seen.gas_words(Some(from), &eth_held(x.held)))))),
        ("bad", text(asked.as_ref().err())),
        ("trying", b(trying)),
        ("fee", text(same.map(|x| seen.fee_words(Some(from), x.fee_cap)))),
        ("amount", text(same.map(|x| bridge::eth_text(x.amount)))),
        ("all", b(all)),
        ("why", text(failed.map(|f| f.human().to_string()))),
        ("next", text(failed.map(|f| f.next()))),
        ("detail", text(failed.map(|f| f.shown()))),
        ("arrive", s(fill1(if arb { Key::BridgeArriveArb } else { Key::BridgeArriveOp }, &mins))),
        ("route", s(fill1(Key::BridgeRouteOf, &name(to)))),
        ("txs", s(fill1(Key::BridgeTxsOne, &name(from)))),
        ("sending", b(sh.tasks.in_flight(Kind::BridgeSend))),
    ])
}

fn data_out(sh: &Shell) -> Value {
    let d = shown::seen(sh).data();
    let archive = sh.archive_now();
    let paths = [Key::SetHomeOfSeat, Key::DataBackupFile, Key::HomeWhere, Key::HomeInstance].map(t);
    let mut details: Vec<(&'static str, Val)> = vec![(t(Key::DataWhere), Val::text(t(Key::PrivateStorage)))];
    details.extend(d.details.into_iter().filter(|(k, _)| !paths.contains(k)));
    let mirror = archive.map(|a| match &a.mirror {
        Mirrored::Never | Mirrored::Gone { .. } | Mirrored::Bad { .. } => (None, a.items),
        Mirrored::At { at, entries, .. } => (Some(crate::when::when(*at)), a.items.saturating_sub(*entries)),
    });
    obj(vec![
        ("backupAt", text(sh.machine.backup.as_ref().map(|x| crate::when::when(x.at)))),
        ("backupName", text(sh.machine.backup.as_ref().map(|x| shown::width::file_name(&x.path)).filter(|x| !x.is_empty()))),
        ("checkedAt", text(sh.reconciled_at.map(|at| crate::when::clock_or_day(at, crate::when::wall_secs())))),
        ("checkedOk", b(sh.reconciled.as_ref().is_some_and(|x| x.1))),
        ("onChain", b(d.on_chain)),
        ("mirror", opt(mirror, |(at, behind)| obj(vec![("at", text(at)), ("behind", len(behind))]))),
        ("hand", turnover::out(sh)),
        ("originals", originals_out()),
        ("details", shown::details(&details)),
    ])
}

fn originals_out() -> Value {
    let kept = super::facts::kept();
    let all: Vec<_> = kept.files().collect();
    let bytes = all.iter().map(|r| r.size).sum::<u64>();
    let said = if all.is_empty() { t(Key::Nothing).to_string() } else { format!("{} \u{b7} {}", fill1(Key::CleanCount, &all.len().to_string()), shown::words::size_say(bytes)) };
    obj(vec![("said", s(said)), ("all", list(all, |r| obj(vec![("content", s(&r.content)), ("name", s(&r.name))])))])
}

fn about_out(sh: &Shell) -> Value {
    let facts = crate::about::Facts::now();
    let fonts = t(Key::FontGroup);
    let details: Vec<(&'static str, Val)> = shown::seen(sh).about_details().into_iter().filter(|(k, _)| *k != fonts).collect();
    obj(vec![("updated", text(facts.updated)), ("small", b(crate::update::small(crate::update::here()))), ("details", shown::details(&details))])
}

pub(super) fn out(sh: &Shell, v: &View<'_>) -> Value {
    let look = sh.machine.appearance.as_deref().unwrap_or(crate::machine::proxy::SYSTEM);
    let chains = sh.settings.chains.iter().map(|c| c.chain_id).filter(|c| v.chain.is_none_or(|x| x == *c));
    obj(vec![
        ("zones", list(crate::when::Zone::ALL, |z| obj(vec![("name", s(z.as_str())), ("said", s(zone_label(z))), ("on", b(z == crate::when::zone()))]))),
        ("appearance", list(["system", "light", "dark"], |a| obj(vec![("name", s(a)), ("said", s(appearance_label(a))), ("on", b(a == look))]))),
        ("keys", selves::keys_more(sh)),
        ("network", obj(vec![("chains", list(chains, |c| chain_out(sh, c))), ("proxy", proxy_out(sh)), ("fault", read_fault(sh)), ("test", b(sh.settings.test_mode()))])),
        ("moving", opt(v.chain.zip(v.moving.as_ref()), |(c, carry)| moving_out(sh, c, carry))),
        ("bridge", opt(v.bridge, |(from, to, typed)| bridge_out(sh, from, to, typed))),
        ("data", data_out(sh)),
        ("about", about_out(sh)),
    ])
}

fn cells_of(kind: &str, cells: &[String]) -> Option<crate::proxycells::Cells> {
    let kind = crate::proxycells::KINDS.iter().find(|(_, name)| *name == kind)?.0;
    let [host, port, user, pass] = cells else { return None };
    Some(crate::proxycells::Cells { kind, host: host.clone(), port: port.clone(), user: user.clone(), pass: crate::secret::Secret::from(pass.clone()) })
}

pub fn proxy_check(kind: &str, cells: &[String]) -> (Option<String>, [String; 4]) {
    use crate::proxycells::Bad;
    let mut said = [const { String::new() }; 4];
    let Some(c) = cells_of(kind, cells) else { return (None, said) };
    match crate::proxycells::check(&c) {
        Ok(whole) => (Some(whole), said),
        Err(bad) => {
            for x in bad {
                let (at, key) = match x {
                    Bad::Host => (0, Key::ProxyBadHost),
                    Bad::Port => (1, Key::ProxyBadPort),
                    Bad::UserMissing => (2, Key::ProxyNeedUser),
                    Bad::UserLong => (2, Key::ProxyBadUserLong),
                    Bad::PassLong => (3, Key::ProxyBadPassLong),
                };
                if !(at < 2 && cells[at].trim().is_empty()) {
                    said[at] = t(key).to_string();
                }
            }
            (None, said)
        }
    }
}

pub fn proxy_split(kind: &str, pasted: &str) -> Option<(String, [String; 4])> {
    let kind = crate::proxycells::KINDS.iter().find(|(_, name)| *name == kind)?.0;
    let c = crate::proxycells::of_address(pasted, kind)?;
    let name = crate::proxycells::KINDS.iter().find(|(k, _)| *k == c.kind)?.1;
    Some((name.to_string(), [c.host, c.port, c.user, c.pass.expose().to_string()]))
}

pub fn mirror_root(manifest: &[u8]) -> Option<String> {
    let v = zikaron::json::parse(manifest).ok()?;
    v.member("root").and_then(Value::as_str).map(str::to_ascii_lowercase)
}

impl Hand {
    pub fn node_refused(&self, chain: u64, typed: &str) -> Option<String> {
        let seen = shown::seen(&self.shell);
        seen.own_chain_node_refused(chain, typed, &seen.own_chain_nodes(chain))
    }

    pub fn mirror_room(&self) -> Result<String, String> {
        let root = self.shell.seat_root().ok_or("no ledger is open")?;
        let kept = self.rooms.kept().join(format!("mirror-{}", root.trim_start_matches("0x")));
        std::fs::create_dir_all(&kept).map_err(|e| e.to_string())?;
        Ok(kept.display().to_string())
    }

    pub(super) fn wants_moving(&mut self, chain: u64) -> Result<Option<usize>, String> {
        let key = (chain, self.shell.rows_gen, self.shell.queue.len());
        if self.moving.as_ref().is_none_or(|(k, _)| *k != key) {
            let got = crate::action::to_carry(&self.shell, chain).map_err(|f| f.human().to_string());
            if matches!(got, Ok(Some(_))) && self.shell.audit_report_in_step().is_none() && !self.shell.tasks.in_flight(Kind::Audit) {
                let _ = crate::action::apply(&mut self.shell, crate::action::Action::Audit);
            }
            self.moving = Some((key, got));
        }
        self.moving.as_ref().map(|(_, got)| got.clone()).unwrap_or(Ok(None))
    }
}
