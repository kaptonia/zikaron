use zikaron::json::{canon_bytes, Value, MAX_INT};
use zikaron_web::say::{int, list, maybe, obj, text};
use zikaron_web::{Stepped, Turn};

pub struct Said {
    pub json: Vec<u8>,
    pub held: Vec<Vec<u8>>,
}

fn part(held: &mut Vec<Vec<u8>>, bytes: Vec<u8>) -> Vec<(&'static str, Value)> {
    held.push(bytes);
    let b = held.last().map(Vec::as_slice).unwrap_or_default();
    vec![("at", int(b.as_ptr() as usize as u64 & MAX_INT)), ("len", int(b.len() as u64))]
}

pub fn stepped(s: &Stepped) -> Said {
    Said { json: canon_bytes(&obj(vec![("applied", text(s.applied.clone())), ("ok", Value::Bool(s.ok))])), held: Vec::new() }
}

pub fn turn(t: Turn) -> Said {
    let mut held = Vec::new();
    let ask = list(t.ask, |r| obj(vec![("body", text(String::from_utf8_lossy(&r.body))), ("ticket", int(r.ticket)), ("url", text(r.url)), ("withinMs", int(r.within_ms))]));
    let save = maybe(t.save, |s| {
        let changes = s
            .changes
            .into_iter()
            .map(|(key, bytes)| {
                let mut m = vec![("key", text(key))];
                match bytes {
                    Some(b) => m.extend(part(&mut held, b)),
                    None => m.push(("at", Value::Null)),
                }
                obj(m)
            })
            .collect();
        obj(vec![("changes", Value::Arr(changes)), ("id", int(s.id))])
    });
    let give = maybe(t.give, |g| {
        let mut m = vec![("id", int(g.id)), ("name", text(g.name)), ("type", text(g.kind))];
        m.extend(part(&mut held, g.bytes));
        obj(m)
    });
    let done = if t.done { Value::Bool(true) } else { Value::Null };
    let v = obj(vec![("ask", ask), ("done", done), ("drop", list(t.drop, int)), ("give", give), ("save", save), ("wakeMs", maybe(t.wake_ms, int))]);
    Said { json: canon_bytes(&v), held }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zikaron_web::{Give, Save};

    #[test]
    fn a_turn_names_the_bytes_it_hands_over() {
        let t = Turn {
            drop: vec![7],
            wake_ms: Some(12),
            save: Some(Save { id: 3, changes: vec![("a/b".into(), Some(vec![1, 2, 3])), ("c".into(), None)] }),
            give: Some(Give { id: 4, name: "x.zikaron".into(), kind: "application/octet-stream", bytes: vec![9; 5] }),
            ..Turn::default()
        };
        let s = turn(t);
        let v = zikaron::json::parse(&s.json).expect("json");
        let changes = v.member("save").and_then(|x| x.member("changes")).and_then(Value::as_arr).expect("changes");
        assert_eq!(changes[0].member("len").and_then(Value::as_int), Some(3));
        assert_eq!(changes[1].member("at"), Some(&Value::Null), "victim: a removed copy the page keeps");
        assert_eq!(s.held, vec![vec![1, 2, 3], vec![9; 5]]);
        assert_eq!(v.member("give").and_then(|g| g.member("name")).and_then(Value::as_str), Some("x.zikaron"));
        assert_eq!((v.member("done"), v.member("wakeMs").and_then(Value::as_int)), (Some(&Value::Null), Some(12)));
        assert_eq!(turn(Turn { done: true, ..Turn::default() }).json, br#"{"ask":[],"done":true,"drop":[],"give":null,"save":null,"wakeMs":null}"#);
    }
}
