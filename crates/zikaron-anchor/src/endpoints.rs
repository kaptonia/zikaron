use zikaron::json::{canon_bytes, Value};

#[derive(Clone, Debug)]
pub struct Reading {
    pub fragment: Value,
    pub sources: Vec<String>,
    pub single_source: bool,
    pub single_source_chains: Vec<u64>,
}

#[derive(Clone, Debug)]
pub struct Disagreement {
    pub sources: Vec<String>,
    pub fragments: Vec<Vec<u8>>,
}

pub fn agree_over(runs: Vec<(String, Value)>, thin: Vec<u64>) -> Result<Reading, Disagreement> {
    crate::seam();
    let places: Vec<Vec<String>> = runs.iter().map(|(n, _)| vec![n.clone()]).collect();
    agree_among(runs, &places, thin)
}

pub fn agree_among(runs: Vec<(String, Value)>, places: &[Vec<String>], thin: Vec<u64>) -> Result<Reading, Disagreement> {
    let sources: Vec<String> = runs.iter().map(|(n, _)| n.clone()).collect();
    let bytes: Vec<Vec<u8>> = runs.iter().map(|(_, v)| canon_bytes(v)).collect();
    let all_same = bytes.windows(2).all(|w| w[0] == w[1]);
    let kept: Vec<usize> = if all_same {
        (0..runs.len()).collect()
    } else {
        match two_alike(&bytes, places) {
            Some(k) => k,
            None => return Err(Disagreement { sources, fragments: bytes }),
        }
    };
    let fragment = kept.first().and_then(|i| runs.get(*i)).map(|(_, v)| v.clone()).unwrap_or(Value::Null);
    let sources: Vec<String> = kept.iter().filter_map(|i| sources.get(*i).cloned()).collect();
    let mut thin = thin;
    thin.sort_unstable();
    thin.dedup();
    Ok(Reading { fragment, sources, single_source: !thin.is_empty(), single_source_chains: thin })
}

pub fn two_alike(bytes: &[Vec<u8>], places: &[Vec<String>]) -> Option<Vec<usize>> {
    let mut groups: Vec<(&[u8], Vec<usize>)> = Vec::new();
    for (i, b) in bytes.iter().enumerate() {
        match groups.iter_mut().find(|(g, _)| *g == b.as_slice()) {
            Some((_, at)) => at.push(i),
            None => groups.push((b.as_slice(), vec![i])),
        }
    }
    let two: Vec<Vec<usize>> = groups
        .into_iter()
        .map(|(_, at)| at)
        .filter(|at| distinct_places(at.iter().flat_map(|i| places.get(*i).into_iter().flatten()).map(String::as_str)) >= 2)
        .collect();
    match two.as_slice() {
        [one] => Some(one.clone()),
        _ => None,
    }
}

pub fn left_out(names: &[String], reading: &Reading) -> Vec<String> {
    names.iter().filter(|n| !reading.sources.contains(n)).cloned().collect()
}

pub fn project(answer: &Value, facts: &[&str]) -> Value {
    match answer {
        Value::Obj(m) => Value::Obj(
            facts
                .iter()
                .filter_map(|f| m.iter().find(|(k, _)| k == f).map(|(k, v)| (k.clone(), v.clone())))
                .collect(),
        ),
        other => other.clone(),
    }
}

pub fn only_behind(row: &[Value], more: &[Value], block_of: impl Fn(&Value) -> Option<u64>) -> bool {
    if row.len() >= more.len() {
        return false;
    }
    let theirs: Vec<Vec<u8>> = more.iter().map(canon_bytes).collect();
    let mine: Vec<Vec<u8>> = row.iter().map(canon_bytes).collect();
    if !mine.iter().all(|m| theirs.contains(m)) {
        return false;
    }
    let last = row.iter().filter_map(&block_of).max();
    more.iter().zip(&theirs).filter(|(_, b)| !mine.contains(b)).all(|(o, _)| match (block_of(o), last) {
        (Some(b), Some(l)) => b > l,
        (Some(_), None) => true,
        (None, _) => false,
    })
}

pub fn agree(runs: Vec<(String, Value)>) -> Result<Reading, Disagreement> {
    let thin = if distinct_places(runs.iter().map(|(n, _)| n.as_str())) < 2 { vec![0] } else { Vec::new() };
    agree_over(runs, thin)
}

pub fn place_of(url: &str) -> String {
    crate::rest::place(url).unwrap_or_else(|| zikaron_net::place_key(url))
}

pub fn places_of<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let names: Vec<&str> = names.into_iter().collect();
    let rest_of = |n: &str| crate::rest::place(n).or_else(|| n.trim().starts_with("rest://").then(|| n.trim().to_string()));
    let rest: Vec<String> = names.iter().filter_map(|n| rest_of(n)).collect();
    names.iter().map(|n| rest_of(n).or_else(|| crate::rest::place_beside(n, &rest)).unwrap_or_else(|| zikaron_net::place_key(n))).collect()
}

pub fn distinct_places<'a>(names: impl IntoIterator<Item = &'a str>) -> usize {
    let mut keys = places_of(names);
    keys.sort();
    keys.dedup();
    keys.len()
}

pub fn thin_chains(places: &[(u64, String)], chains: &[u64]) -> Vec<u64> {
    let mut thin: Vec<u64> = chains
        .iter()
        .copied()
        .filter(|c| distinct_places(places.iter().filter(|(x, _)| x == c).map(|(_, u)| u.as_str())) < 2)
        .collect();
    thin.sort_unstable();
    thin.dedup();
    thin
}

impl Reading {
    pub fn value(&self) -> Value {
        Value::Obj(vec![
            ("fragment".into(), self.fragment.clone()),
            ("singleSource".into(), Value::Bool(self.single_source)),
            (
                "singleSourceChains".into(),
                Value::Arr(self.single_source_chains.iter().map(|c| Value::Int(*c)).collect()),
            ),
            ("sources".into(), Value::Arr(self.sources.iter().map(|s| Value::Str(s.clone())).collect())),
        ])
    }
}

thread_local! {
    static STOPS: std::cell::RefCell<Vec<std::sync::Arc<std::sync::atomic::AtomicBool>>> = const { std::cell::RefCell::new(Vec::new()) };
}

pub fn stopped() -> bool {
    STOPS.with(|s| s.borrow().iter().any(|m| m.load(std::sync::atomic::Ordering::SeqCst)))
}

fn under<R>(marks: Vec<std::sync::Arc<std::sync::atomic::AtomicBool>>, work: impl FnOnce() -> R) -> R {
    struct Back(Vec<std::sync::Arc<std::sync::atomic::AtomicBool>>);
    impl Drop for Back {
        fn drop(&mut self) {
            let before = std::mem::take(&mut self.0);
            STOPS.with(|s| *s.borrow_mut() = before);
        }
    }
    let before = STOPS.with(|s| std::mem::replace(&mut *s.borrow_mut(), marks));
    let _back = Back(before);
    work()
}

pub use zikaron_together::{Each, Got};

pub fn each_chain<P, R, E>(chains: Vec<Each<P>>, work: impl Fn(u64, P) -> Result<R, E> + Send + Sync + 'static, land: impl FnMut(u64, &Got<R, E>)) -> Vec<(u64, Got<R, E>)>
where
    P: Send + 'static,
    R: Send + 'static,
    E: Send + 'static,
{
    let action = crate::action::current().map(|a| a.worker());
    let marks = STOPS.with(|s| s.borrow().clone());
    let reading = crate::oneread::is_open();
    let carried = std::sync::Mutex::new((action, marks));
    zikaron_together::read(
        chains,
        move |chain, part, stop| {
            let (action, mut marks) = carried.lock().unwrap_or_else(|e| e.into_inner()).clone();
            marks.push(stop.flag());
            crate::action::within(action, || under(marks, || if reading { crate::oneread::one_read(|| work(chain, part)) } else { work(chain, part) }))
        },
        land,
    )
}

pub fn each_chain_here<P, R, E>(chains: Vec<(u64, P)>, work: impl Fn(u64, P) -> Result<R, E> + Sync, land: impl FnMut(u64, &Got<R, E>)) -> Vec<(u64, Got<R, E>)>
where
    P: Send,
    R: Send,
    E: Send,
{
    let action = crate::action::current().map(|a| a.worker());
    let marks = STOPS.with(|s| s.borrow().clone());
    let reading = crate::oneread::is_open();
    let carried = std::sync::Mutex::new((action, marks));
    zikaron_together::read_here(
        chains,
        |chain, part| {
            let (action, marks) = carried.lock().unwrap_or_else(|e| e.into_inner()).clone();
            crate::action::within(action, || under(marks, || if reading { crate::oneread::one_read(|| work(chain, part)) } else { work(chain, part) }))
        },
        land,
    )
}

pub const GRACE_LEAST: std::time::Duration = std::time::Duration::from_secs(3);

thread_local! {
    static GRACE_SET: std::cell::Cell<Option<std::time::Duration>> = const { std::cell::Cell::new(None) };
}

pub fn set_grace(d: Option<std::time::Duration>) {
    match crate::action::current() {
        Some(a) => a.set_grace(d),
        None => GRACE_SET.with(|g| g.set(d)),
    }
}

pub(crate) fn grace_set() -> Option<std::time::Duration> {
    crate::action::current().map_or_else(|| GRACE_SET.with(std::cell::Cell::get), |a| a.grace())
}

pub fn grace_after(first: std::time::Duration) -> std::time::Duration {
    grace_set().unwrap_or_else(|| (first * 2).max(GRACE_LEAST))
}

pub enum Where<T, H> {
    Away(T),
    Here(H),
}

pub fn until_enough<T, R>(items: Vec<T>, work: impl Fn(T) -> R + Send + Sync + 'static, lost: impl Fn() -> R, enough: impl FnMut(&[Option<R>]) -> bool, answered: impl Fn(&R) -> bool) -> Vec<Option<R>>
where
    T: Send + 'static,
    R: Send + 'static,
{
    until_enough_here(items.into_iter().map(Where::Away).collect(), work, |h: std::convert::Infallible| match h {}, lost, enough, answered)
}

pub fn until_enough_here<T, H, R>(items: Vec<Where<T, H>>, work: impl Fn(T) -> R + Send + Sync + 'static, mut here: impl FnMut(H) -> R, lost: impl Fn() -> R, mut enough: impl FnMut(&[Option<R>]) -> bool, answered: impl Fn(&R) -> bool) -> Vec<Option<R>>
where
    T: Send + 'static,
    R: Send + 'static,
{
    use std::sync::{atomic::AtomicBool, mpsc, Arc, Mutex};
    let n = items.len();
    let mut slots: Vec<Option<R>> = (0..n).map(|_| None).collect();
    if n == 1 {
        slots[0] = items.into_iter().next().map(|item| match item {
            Where::Away(t) => work(t),
            Where::Here(h) => here(h),
        });
        return slots;
    }
    if n == 0 {
        return slots;
    }
    let mark = Arc::new(AtomicBool::new(false));
    let mut marks = STOPS.with(|s| s.borrow().clone());
    marks.push(mark.clone());
    let began = std::time::Instant::now();
    let work = Arc::new(work);
    let action = crate::action::current().map(|a| a.worker());
    let (tx, rx) = mpsc::channel::<(usize, Option<R>)>();
    let mut failed: Vec<Arc<Mutex<Option<T>>>> = Vec::new();
    let mut failed_at: Vec<usize> = Vec::new();
    let mut locals: Vec<(usize, H)> = Vec::new();
    let mut started = 0usize;
    for (i, item) in items.into_iter().enumerate() {
        let t = match item {
            Where::Away(t) => t,
            Where::Here(h) => {
                locals.push((i, h));
                continue;
            }
        };
        let slot = Arc::new(Mutex::new(Some(t)));
        let (work, action, marks, tx, taken) = (work.clone(), action.clone(), marks.clone(), tx.clone(), slot.clone());
        let thread = std::thread::Builder::new().name(format!("zikaron-ask-{i}")).spawn(move || {
            let item = taken.lock().unwrap_or_else(|e| e.into_inner()).take();
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::action::within(action, || under(marks, || item.map(|t| work(t))))));
            let _ = tx.send((i, got.ok().flatten()));
        });
        match thread {
            Ok(_) => started += 1,
            Err(_) => {
                failed.push(slot);
                failed_at.push(i);
            }
        }
    }
    drop(tx);
    let stop = |slots: Vec<Option<R>>| {
        mark.store(true, std::sync::atomic::Ordering::SeqCst);
        slots
    };
    let asked_here = !locals.is_empty();
    for (i, h) in locals {
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| under(marks.clone(), || here(h))));
        slots[i] = Some(got.unwrap_or_else(|_| lost()));
    }
    if asked_here && enough(&slots) {
        return stop(slots);
    }
    for (slot, i) in failed.into_iter().zip(failed_at) {
        let item = slot.lock().unwrap_or_else(|e| e.into_inner()).take();
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| under(marks.clone(), || item.map(|t| work(t)))));
        slots[i] = Some(got.ok().flatten().unwrap_or_else(&lost));
        if enough(&slots) {
            return stop(slots);
        }
    }
    let mut until: Option<std::time::Instant> = slots.iter().flatten().any(&answered).then(|| std::time::Instant::now() + grace_after(began.elapsed()));
    for _ in 0..started {
        let came = match until {
            None => rx.recv().ok(),
            Some(at) => rx.recv_timeout(at.saturating_duration_since(std::time::Instant::now())).ok(),
        };
        let Some((i, got)) = came else { break };
        slots[i] = Some(got.unwrap_or_else(&lost));
        if enough(&slots) {
            return stop(slots);
        }
        if until.is_none() && slots[i].as_ref().is_some_and(&answered) {
            until = Some(std::time::Instant::now() + grace_after(began.elapsed()));
        }
    }
    for s in slots.iter_mut().filter(|s| s.is_none()) {
        *s = Some(lost());
    }
    stop(slots)
}

#[allow(clippy::type_complexity)]
pub fn ask_each(nodes: Vec<(String, Box<dyn crate::rpc::Endpoint + Send>)>, method: &str, params: &Value, mut enough: impl FnMut(&[(String, Option<&Result<crate::wire::W, crate::rpc::Trouble>>)]) -> bool) -> Vec<(String, Option<Result<crate::wire::W, crate::rpc::Trouble>>)> {
    let names: Vec<String> = nodes.iter().map(|(n, _)| n.clone()).collect();
    let (m, p) = (method.to_string(), params.clone());
    let seen = names.clone();
    until_enough(
        nodes,
        move |(_, mut ep)| crate::patience::ask(ep.as_mut(), &m, &p),
        || Err(crate::rpc::Trouble::Transport(crate::rpc::Broke::Short)),
        |slots| {
            let view: Vec<(String, Option<&Result<crate::wire::W, crate::rpc::Trouble>>)> = seen.iter().cloned().zip(slots.iter().map(Option::as_ref)).collect();
            enough(&view)
        },
        |got: &Result<crate::wire::W, crate::rpc::Trouble>| got.is_ok(),
    )
    .into_iter()
    .zip(names)
    .map(|(got, name)| (name, got))
    .collect()
}

#[allow(clippy::type_complexity)]
pub fn all_in(got: Vec<(String, Option<Result<crate::wire::W, crate::rpc::Trouble>>)>) -> Vec<(String, Result<crate::wire::W, crate::rpc::Trouble>)> {
    got.into_iter().map(|(n, a)| (n, a.unwrap_or(Err(crate::rpc::Trouble::Transport(crate::rpc::Broke::Short))))).collect()
}

#[allow(clippy::type_complexity)]
pub fn every_answer(_: &[(String, Option<&Result<crate::wire::W, crate::rpc::Trouble>>)]) -> bool {
    false
}

pub fn every<S>(_: &[S]) -> bool {
    false
}

pub const REST_FIRST: std::time::Duration = std::time::Duration::from_secs(2);
pub const REST_MOST: std::time::Duration = std::time::Duration::from_secs(30);

struct Rest {
    until: std::time::Instant,
    length: std::time::Duration,
}

struct Limit {
    last: std::time::Instant,
    said: crate::rpc::Trouble,
    rest: Option<Rest>,
    run: Option<(usize, std::time::Instant)>,
}

static LIMITS: std::sync::Mutex<std::collections::BTreeMap<(String, String), Limit>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

thread_local! {
    static LIMIT_AHEAD: std::cell::Cell<std::time::Duration> = const { std::cell::Cell::new(std::time::Duration::ZERO) };
}

fn limits() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<(String, String), Limit>> {
    LIMITS.lock().unwrap_or_else(|e| e.into_inner())
}

static LIMIT_AHEAD_ALL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn limit_clock() -> std::time::Instant {
    std::time::Instant::now() + LIMIT_AHEAD.with(std::cell::Cell::get) + std::time::Duration::from_millis(LIMIT_AHEAD_ALL.load(std::sync::atomic::Ordering::SeqCst))
}

pub fn move_limit_clock_all(d: std::time::Duration) {
    LIMIT_AHEAD_ALL.fetch_add(u64::try_from(d.as_millis()).unwrap_or(u64::MAX), std::sync::atomic::Ordering::SeqCst);
}

pub fn move_limit_clock(d: std::time::Duration) {
    LIMIT_AHEAD.with(|a| a.set(a.get() + d));
}

pub const WHOLE_AT: usize = 3;

#[derive(Default)]
struct Whole {
    place: String,
    methods: std::collections::BTreeSet<String>,
    rest: Option<(Rest, crate::rpc::Trouble)>,
}

static WHOLES: std::sync::Mutex<std::collections::BTreeMap<String, Whole>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

fn wholes() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, Whole>> {
    WHOLES.lock().unwrap_or_else(|e| e.into_inner())
}

type Tables = std::collections::BTreeMap<u64, std::collections::BTreeSet<String>>;

static TABLES: std::sync::Mutex<Tables> = std::sync::Mutex::new(Tables::new());

fn tables() -> std::sync::MutexGuard<'static, Tables> {
    TABLES.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn table_is(chain: u64, places: Vec<String>) {
    tables().insert(chain, places.into_iter().collect());
}

pub fn table_holds(chain: u64, places: Vec<String>) {
    tables().entry(chain).or_default().extend(places);
}

pub fn forget_tables() {
    tables().clear();
}

fn stands_beside_another(place: &str) -> bool {
    let t = tables();
    let mut of = t.values().filter(|x| x.contains(place)).peekable();
    of.peek().is_some() && of.all(|x| x.len() > 1)
}

fn refusing_at(at: &str, place: &str) -> String {
    let Some((base, _)) = crate::rest::of_lane(at) else { return place.to_string() };
    let key = crate::rest::service_key(base).and_then(|s| crate::rest::key_of(&s)).unwrap_or_default();
    let mut h = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(&key, &mut h);
    format!("{at} {:x}", std::hash::Hasher::finish(&h))
}

pub fn turned_away(place: &str) -> bool {
    let now = limit_clock();
    wholes().values().any(|w| w.place == place && w.rest.as_ref().is_some_and(|(r, said)| now < r.until && crate::patience::turns_away(said)))
}

fn a_method_rests(kept: &str, place: &str, method: &str, said: &crate::rpc::Trouble, now: std::time::Instant) {
    if !stands_beside_another(place) {
        return;
    }
    let mut all = wholes();
    let w = all.entry(kept.to_string()).or_default();
    w.place = place.to_string();
    w.methods.insert(method.to_string());
    if w.rest.is_none() && w.methods.len() >= WHOLE_AT {
        w.rest = Some((Rest { until: now + REST_FIRST, length: REST_FIRST }, said.clone()));
    }
}

fn whole_rests(kept: &str, place: &str, method: &str, now: std::time::Instant) -> Option<crate::rpc::Trouble> {
    if method == crate::rpc::BROADCAST || !stands_beside_another(place) {
        return None;
    }
    wholes().get(kept).and_then(|w| w.rest.as_ref()).filter(|(r, _)| now < r.until).map(|(_, said)| said.clone())
}

fn whole_probe(kept: &[String], place: &str, now: std::time::Instant) -> Option<Gate> {
    if !stands_beside_another(place) {
        return None;
    }
    let mut all = wholes();
    let resting = |w: &Whole| w.rest.as_ref().filter(|(r, _)| now < r.until).map(|(_, said)| said.clone());
    if let Some(said) = kept.iter().find_map(|k| all.get(k).and_then(resting)) {
        return Some(Gate::Rests(said));
    }
    let mut probe = None;
    for k in kept {
        if let Some((r, _)) = all.get_mut(k).and_then(|w| w.rest.as_mut()) {
            r.until = now + r.length;
            probe = Some(Gate::Probe);
        }
    }
    probe
}

fn whole_again(kept: &str, said: &crate::rpc::Trouble, now: std::time::Instant) -> bool {
    let mut all = wholes();
    let Some((r, was)) = all.get_mut(kept).and_then(|w| w.rest.as_mut()) else { return false };
    r.length = (r.length * 2).min(REST_MOST);
    r.until = now + r.length;
    *was = said.clone();
    true
}

fn whole_answered(place: &str) {
    wholes().remove(place);
}

fn answered_at(at: &str, place: &str) {
    whole_answered(place);
    whole_answered(&refusing_at(at, place));
}

pub fn forget_limits() {
    limits().clear();
    wholes().clear();
}

pub fn forget_limits_of(place: &str) {
    limits().retain(|(p, _), _| p != place);
    wholes().retain(|_, w| w.place != place);
}

fn key(place: &str, method: &str) -> (String, String) {
    (place.to_string(), method.to_string())
}

pub fn note_limited(place: &str, method: &str, said: &crate::rpc::Trouble) {
    let now = limit_clock();
    let mut l = limits();
    match l.get_mut(&key(place, method)) {
        Some(x) => {
            x.last = now;
            x.said = said.clone();
        }
        None => {
            l.insert(key(place, method), Limit { last: now, said: said.clone(), rest: None, run: None });
        }
    }
}

pub fn limited_since(place: &str, method: &str, since: std::time::Instant) -> bool {
    limits().get(&key(place, method)).is_some_and(|x| x.last >= since)
}

pub fn limited_in_action(place: &str, method: &str) -> bool {
    crate::action::opened().is_some_and(|t| limited_since(place, method, t))
}

pub fn resting(place: &str, method: &str) -> Option<crate::rpc::Trouble> {
    let now = limit_clock();
    let own = limits().get(&key(place, method)).filter(|x| x.rest.as_ref().is_some_and(|r| now < r.until)).map(|x| x.said.clone());
    own.or_else(|| whole_rests(place, place, method, now))
}

pub fn rest(place: &str, method: &str, said: &crate::rpc::Trouble) {
    note_limited(place, method, said);
    let now = limit_clock();
    if let Some(x) = limits().get_mut(&key(place, method)) {
        begin_rest(x, now);
    }
    a_method_rests(place, place, method, said, now);
}

fn begin_rest(x: &mut Limit, now: std::time::Instant) {
    if x.rest.as_ref().is_none_or(|r| now >= r.until) {
        let length = x.rest.as_ref().map_or(REST_FIRST, |r| r.length);
        x.rest = Some(Rest { until: now + length, length });
        x.run = None;
    }
}

pub fn limits_rest(count: usize, since: std::time::Duration, pauses: &[std::time::Duration]) -> bool {
    count > pauses.len() && since >= pauses.iter().sum::<std::time::Duration>()
}

pub(crate) enum Gate {
    Open,
    Probe,
    Rests(crate::rpc::Trouble),
}

pub(crate) fn gate(at: &str, place: &str, method: &str) -> Gate {
    let mut kept = vec![place.to_string(), refusing_at(at, place)];
    kept.dedup();
    let now = limit_clock();
    let mut l = limits();
    let own = l.get_mut(&key(place, method)).and_then(|x| {
        let said = x.said.clone();
        x.rest.as_mut().map(|r| (r, said))
    });
    if let Some((r, said)) = &own {
        if now < r.until {
            return Gate::Rests(said.clone());
        }
    }
    let whole = whole_probe(&kept, place, now);
    if let Some(Gate::Rests(said)) = whole {
        return Gate::Rests(said);
    }
    match own {
        Some((r, _)) => {
            r.until = now + r.length;
            Gate::Probe
        }
        None => whole.unwrap_or(Gate::Open),
    }
}

pub(crate) fn heard(at: &str, place: &str, method: &str, got: &Result<crate::wire::W, crate::rpc::Trouble>, probe: bool) {
    heard_in(at, place, method, got, probe, true);
}

fn heard_in(at: &str, place: &str, method: &str, got: &Result<crate::wire::W, crate::rpc::Trouble>, probe: bool, in_row: bool) {
    match got {
        Ok(_) => {
            if let Some(x) = limits().get_mut(&key(place, method)) {
                x.rest = None;
                x.run = None;
            }
            answered_at(at, place);
        }
        Err(t @ crate::rpc::Trouble::Transport(crate::rpc::Broke::Late { deadline, .. })) if !probe && *deadline >= zikaron_net::Limits::from_env().deadline => {
            note_limited(place, method, t);
            let now = limit_clock();
            if let Some(x) = limits().get_mut(&key(place, method)) {
                begin_rest(x, now);
            }
        }
        Err(t) if crate::patience::class_of(t) == crate::patience::Class::RateLimited || (probe && crate::patience::class_of(t) == crate::patience::Class::Timeout) => {
            if probe {
                note_limited(place, method, t);
                let now = limit_clock();
                if let Some(r) = limits().get_mut(&key(place, method)).and_then(|x| x.rest.as_mut()) {
                    r.length = (r.length * 2).min(REST_MOST);
                    r.until = now + r.length;
                }
                whole_again(place, t, now);
                a_method_rests(place, place, method, t, now);
            } else {
                limited_in_a_row(place, method, t, in_row);
            }
        }
        Err(t) => {
            if probe {
                if let Some(x) = limits().get_mut(&key(place, method)) {
                    x.rest = None;
                    x.run = None;
                }
            }
            if crate::patience::turns_away(t) {
                let (now, kept) = (limit_clock(), refusing_at(at, place));
                if kept != place && probe {
                    whole_answered(place);
                }
                if !(probe && whole_again(&kept, t, now)) && in_row {
                    a_method_rests(&kept, place, method, t, now);
                }
            } else if probe || matches!(t, crate::rpc::Trouble::Node(_)) {
                answered_at(at, place);
            }
        }
    }
}

fn limited_in_a_row(place: &str, method: &str, said: &crate::rpc::Trouble, in_row: bool) {
    let pauses = crate::patience::pauses(crate::patience::Class::RateLimited);
    let now = limit_clock();
    let mut l = limits();
    let x = l.entry(key(place, method)).or_insert_with(|| Limit { last: now, said: said.clone(), rest: None, run: None });
    x.last = now;
    x.said = said.clone();
    if !in_row || x.rest.is_some() {
        return;
    }
    let (count, from) = x.run.map_or((1, now), |(n, from)| (n + 1, from));
    x.run = Some((count, from));
    if limits_rest(count, now.saturating_duration_since(from), &pauses) {
        begin_rest(x, now);
        drop(l);
        a_method_rests(place, place, method, said, now);
    }
}

pub const LACK_FOR: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

static LACKS: std::sync::Mutex<std::collections::BTreeMap<(String, String), crate::settled::Lack>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

static LACKS_TAKEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn clock() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn stands(l: &crate::settled::Lack, now: u64) -> bool {
    now.checked_sub(l.at).is_some_and(|age| age <= LACK_FOR.as_secs())
}

fn lacks(now: u64) -> std::sync::MutexGuard<'static, std::collections::BTreeMap<(String, String), crate::settled::Lack>> {
    let mut g = LACKS.lock().unwrap_or_else(|e| e.into_inner());
    if !LACKS_TAKEN.load(std::sync::atomic::Ordering::SeqCst) {
        if let Some(notes) = crate::settled::notes() {
            for (key, l) in notes.lacks {
                if stands(&l, now) {
                    g.entry(key).or_insert(l);
                }
            }
            LACKS_TAKEN.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }
    g
}

pub fn lacking(place: &str, method: &str) -> Option<String> {
    let place = &crate::settled::spell(place);
    let now = clock();
    lacks(now).get(&(place.to_string(), method.to_string())).filter(|l| stands(l, now)).map(|l| l.said.clone())
}

pub fn remember_lack(place: &str, method: &str, said: &str) {
    let place = &crate::settled::spell(place);
    let now = clock();
    let lack = crate::settled::Lack { said: said.to_string(), at: now };
    lacks(now).insert((place.to_string(), method.to_string()), lack.clone());
    crate::settled::keep_lack(place, method, lack, now.saturating_sub(LACK_FOR.as_secs()));
}

pub fn forget_lacks() {
    LACKS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    LACKS_TAKEN.store(false, std::sync::atomic::Ordering::SeqCst);
}

pub struct Remembering {
    at: String,
    ep: Box<dyn crate::rpc::Endpoint + Send>,
}

pub fn remembering(at: &str, ep: Box<dyn crate::rpc::Endpoint + Send>) -> Box<dyn crate::rpc::Endpoint + Send> {
    Box::new(Remembering { at: at.to_string(), ep })
}

impl Remembering {
    fn asked(&mut self, method: &str, params: &Value, ask: impl FnOnce(&mut dyn crate::rpc::Endpoint) -> Result<crate::wire::W, crate::rpc::Trouble>) -> Result<crate::wire::W, crate::rpc::Trouble> {
        if method == crate::rpc::BROADCAST {
            let tx = match params {
                Value::Arr(ps) => ps.first().and_then(Value::as_str).and_then(zikaron::hexfmt::decode).filter(|raw| !raw.is_empty()).map(|raw| zikaron::cryptox::keccak256(&raw)),
                _ => None,
            };
            let head = crate::action::head_of(&self.at);
            let out = ask(self.ep.as_mut());
            crate::action::sent_on(tx.as_ref(), head);
            return out;
        }
        if stopped() || crate::action::unwanted() {
            return Err(crate::rpc::Trouble::Transport(crate::rpc::Broke::Short));
        }
        let place = self.ep.place();
        if let Some(said) = lacking(&place, method) {
            return Err(crate::rpc::Trouble::Node(said));
        }
        if let Some(w) = crate::action::answer_for(&self.at, method, params) {
            return Ok(w);
        }
        let probe = match gate(&self.at, &place, method) {
            Gate::Rests(t) => return Err(t),
            Gate::Probe => true,
            Gate::Open => false,
        };
        crate::action::give_way();
        let out = ask(self.ep.as_mut());
        heard(&self.at, &place, method, &out, probe);
        match &out {
            Ok(w) => crate::action::note(&self.at, method, params, w),
            Err(crate::rpc::Trouble::Node(said)) if over_blocks_by_code(method, params, said) => {}
            Err(t @ crate::rpc::Trouble::Node(said)) if crate::patience::lacks_the_method(method, t) => remember_lack(&place, method, said),
            Err(_) => {}
        }
        out
    }
}

fn over_blocks_by_code(method: &str, params: &Value, said: &str) -> bool {
    crate::patience::log_span(method, params).is_some_and(|n| n > 1) && crate::said::lack_said(said) == Some(crate::said::LackSaid::Code)
}

impl crate::rpc::Endpoint for Remembering {
    fn call(&mut self, method: &str, params: &Value) -> Result<crate::wire::W, crate::rpc::Trouble> {
        self.asked(method, params, |ep| ep.call(method, params))
    }
    fn call_batch(&mut self, asks: &[crate::rpc::Ask<'_>]) -> Option<Result<crate::rpc::Batched, crate::rpc::Trouble>> {
        if stopped() || crate::action::unwanted() {
            return Some(Err(crate::rpc::Trouble::Transport(crate::rpc::Broke::Short)));
        }
        let place = self.ep.place();
        let mut out: crate::rpc::Batched = asks.iter().map(|(m, p)| crate::action::answered(&self.at, m, p).map(Ok)).collect();
        let mut left: Vec<usize> = (0..asks.len()).filter(|i| out[*i].is_none() && !crate::action::held_ahead(&self.at, asks[*i].0, &asks[*i].1) && asks[*i].0 != crate::rpc::BROADCAST && lacking(&place, asks[*i].0).is_none()).collect();
        let mut probes: Vec<bool> = Vec::new();
        left.retain(|i| match gate(&self.at, &place, asks[*i].0) {
            Gate::Rests(t) => {
                out[*i] = Some(Err(t));
                false
            }
            g => {
                probes.push(matches!(g, Gate::Probe));
                true
            }
        });
        if left.is_empty() {
            return Some(Ok(out));
        }
        let asked: Vec<crate::rpc::Ask<'_>> = left.iter().map(|i| (asks[*i].0, asks[*i].1.clone())).collect();
        crate::action::give_way();
        let got = match self.ep.call_batch(&asked)? {
            Ok(g) => g,
            Err(t) => {
                for (i, probe) in left.iter().zip(&probes) {
                    heard_in(&self.at, &place, asks[*i].0, &Err(t.clone()), *probe, false);
                }
                return Some(Err(t));
            }
        };
        for ((i, a), probe) in left.into_iter().zip(got).zip(probes) {
            if let Some(answer) = &a {
                heard_in(&self.at, &place, asks[i].0, answer, probe, false);
            }
            if let Some(Ok(w)) = &a {
                let (method, params) = &asks[i];
                crate::action::noted_once(&self.at, method, params, w);
            }
            out[i] = a;
        }
        Some(Ok(out))
    }
    fn another(&self) -> Option<Box<dyn crate::rpc::Endpoint + Send>> {
        Some(remembering(&self.at, self.ep.another()?))
    }
    fn call_within(&mut self, method: &str, params: &Value, within: std::time::Duration) -> Result<crate::wire::W, crate::rpc::Trouble> {
        self.asked(method, params, |ep| ep.call_within(method, params, within))
    }
    fn waits_out_limits(&self, method: &str) -> bool {
        self.ep.waits_out_limits(method)
    }
    fn asks_a_node(&self) -> bool {
        self.ep.asks_a_node()
    }
    fn name(&self) -> String {
        self.ep.name()
    }
    fn place(&self) -> String {
        self.ep.place()
    }
}

#[cfg(test)]
mod limit_tests;

#[cfg(test)]
mod lack_tests {
    use super::*;

    #[test]
    fn a_lack_stands_a_day() {
        let l = |at: u64| crate::settled::Lack { said: String::new(), at };
        let day = LACK_FOR.as_secs();
        assert!(stands(&l(1000), 1000));
        assert!(stands(&l(1000), 1000 + day));
        assert!(!stands(&l(1000), 1000 + day + 1));
        assert!(!stands(&l(1000), 999));
    }
}

#[cfg(test)]
mod behind_tests {
    use super::*;

    fn log(block: u64, tag: &str) -> Value {
        Value::Obj(vec![("blockNumber".into(), Value::Str(format!("0x{block:x}"))), ("tag".into(), Value::Str(tag.into()))])
    }

    fn block(v: &Value) -> Option<u64> {
        v.member("blockNumber").and_then(Value::as_str).and_then(|x| u64::from_str_radix(x.trim_start_matches("0x"), 16).ok())
    }

    #[test]
    fn a_rest_rows_logs_are_only_behind_when_they_stop_short() {
        let full = vec![log(5, "a"), log(7, "b"), log(9, "c")];
        assert!(only_behind(&full[..2], &full, block), "the last block missing");
        assert!(only_behind(&full[..1], &full, block), "the last two blocks missing");
        assert!(only_behind(&[], &full, block), "none given yet");
        assert!(!only_behind(&full, &full, block), "the same answer is not behind");
        assert!(!only_behind(&[log(5, "a"), log(9, "c")], &full, block), "a log missing in the middle contradicts");
        assert!(!only_behind(&[log(5, "a"), log(6, "x")], &full, block), "a log the other does not give contradicts");
        assert!(!only_behind(&[log(5, "a"), log(7, "b")], &[log(5, "a"), log(7, "b"), log(7, "c")], block), "a block of its own given in part");
    }
}
