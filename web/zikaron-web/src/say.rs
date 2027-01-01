use zikaron::json::Value;

pub fn text(s: impl Into<String>) -> Value {
    Value::Str(s.into())
}

pub fn maybe<T>(x: Option<T>, of: impl FnOnce(T) -> Value) -> Value {
    x.map_or(Value::Null, of)
}

pub fn int(n: impl TryInto<u64>) -> Value {
    Value::Int(n.try_into().unwrap_or(zikaron::json::MAX_INT).min(zikaron::json::MAX_INT))
}

pub fn list<T>(xs: impl IntoIterator<Item = T>, of: impl Fn(T) -> Value) -> Value {
    Value::Arr(xs.into_iter().map(of).collect())
}

pub fn texts<S: AsRef<str>>(xs: &[S]) -> Value {
    list(xs, |x| text(x.as_ref()))
}

pub fn obj(members: Vec<(&str, Value)>) -> Value {
    Value::Obj(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub what: &'static str,
    pub next: Option<&'static str>,
    pub args: Vec<String>,
    pub detail: Option<String>,
}

impl Fault {
    pub fn new(what: &'static str) -> Fault {
        Fault { what, next: None, args: Vec::new(), detail: None }
    }

    pub fn next(self, next: &'static str) -> Fault {
        Fault { next: Some(next), ..self }
    }

    pub fn args(self, args: Vec<String>) -> Fault {
        Fault { args, ..self }
    }

    pub fn detail(self, detail: impl Into<String>) -> Fault {
        Fault { detail: Some(detail.into()).filter(|d| !d.is_empty()), ..self }
    }

    pub fn value(&self) -> Value {
        obj(vec![("what", text(self.what)), ("next", maybe(self.next, text)), ("args", texts(&self.args)), ("detail", maybe(self.detail.clone(), text))])
    }
}

impl From<zikaron_vault::Trouble> for Fault {
    fn from(t: zikaron_vault::Trouble) -> Fault {
        use zikaron_vault::Code;
        match t.code {
            Code::Locked => Fault::new("FaultWhatLocked"),
            _ => Fault::new("FaultWhatWorkerPanicked").detail(format!("{:?} {}", t.code, t.tail).trim_end()),
        }
    }
}
