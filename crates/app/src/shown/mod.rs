use zikaron::json::Value;

pub mod alerts;
pub mod gate;
pub mod grants;
pub mod held;
pub mod home;
pub mod kit;
pub mod ledger;
pub mod persona;
pub mod reroot;
pub mod said;
pub mod send;
pub mod settings;
pub mod verify;
pub mod wizard;
pub mod words;
pub mod works;

pub use zikaron_ui::datepick;
pub use zikaron_ui::fonts;
pub use zikaron_ui::kv::Val;
pub use zikaron_ui::lasts;
pub use zikaron_ui::layer::Amount;
pub use zikaron_ui::mark::Mark;
pub use zikaron_ui::palette::Tone as PillTone;
pub use zikaron_ui::width;

pub fn short(id: &str) -> String {
    zikaron_ui::card::short(id)
}

#[derive(Clone, Copy)]
pub struct Seen<'a> {
    pub shell: &'a crate::shell::Shell,
}

pub fn seen(shell: &crate::shell::Shell) -> Seen<'_> {
    Seen { shell }
}

pub fn shade(t: PillTone) -> &'static str {
    match t {
        PillTone::Ok => "ok",
        PillTone::Warn => "warn",
        PillTone::Bad => "bad",
        PillTone::Grey => "grey",
        PillTone::Blue => "blue",
    }
}

pub fn mark_shade(m: Mark) -> &'static str {
    match m {
        Mark::Ok => "ok",
        Mark::Warn => "warn",
        Mark::Bad => "bad",
        Mark::Todo => "grey",
        Mark::Busy | Mark::Work => "blue",
    }
}

pub fn obj(rows: Vec<(&str, Value)>) -> Value {
    Value::Obj(rows.into_iter().filter(|(_, v)| *v != Value::Null).map(|(k, v)| (k.to_string(), v)).collect())
}

pub fn s(x: impl Into<String>) -> Value {
    Value::Str(x.into())
}

pub fn n(x: u64) -> Value {
    Value::Int(x.min(zikaron::json::MAX_INT))
}

pub fn len(x: usize) -> Value {
    n(x as u64)
}

pub fn b(x: bool) -> Value {
    Value::Bool(x)
}

pub fn wei(x: u128) -> Value {
    s(x.to_string())
}

pub fn opt<T>(x: Option<T>, say: impl FnOnce(T) -> Value) -> Value {
    x.map_or(Value::Null, say)
}

pub fn text(x: Option<impl Into<String>>) -> Value {
    opt(x, s)
}

pub fn list<T>(rows: impl IntoIterator<Item = T>, say: impl FnMut(T) -> Value) -> Value {
    Value::Arr(rows.into_iter().map(say).collect())
}

pub fn state(word: impl Into<String>, shade: &str, kind: &str) -> Value {
    obj(vec![("word", s(word)), ("shade", s(shade)), ("kind", s(kind))])
}

pub fn marked(m: Mark, word: impl Into<String>) -> Value {
    state(word, mark_shade(m), m.as_str())
}

pub fn val(v: &Val) -> Value {
    match v {
        Val::Text(x) => obj(vec![("form", s("text")), ("text", s(x))]),
        Val::Mono(x) => obj(vec![("form", s("mono")), ("text", s(x))]),
        Val::Figure(x) => obj(vec![("form", s("figure")), ("text", s(x))]),
        Val::Quiet(x) => obj(vec![("form", s("quiet")), ("text", s(x))]),
        Val::Mark(m, x) => obj(vec![("form", s("mark")), ("state", marked(*m, x))]),
        Val::Amount(a) => obj(vec![("form", s("amount")), ("text", s(&a.shown)), ("whole", s(&a.whole))]),
        Val::Loading(_) => obj(vec![("form", s("loading"))]),
    }
}

pub fn details<K: AsRef<str>>(rows: &[(K, Val)]) -> Value {
    list(rows, |(k, v)| obj(vec![("key", s(k.as_ref())), ("value", val(v))]))
}
