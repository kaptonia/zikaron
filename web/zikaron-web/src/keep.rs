use std::cell::{Cell, RefCell};
use zikaron::json::{self, Value};
use zikaron_webread::Keep;

pub const KEY: &str = "web-logs";
pub const FORM: &str = "zikaron-web/logs/1";

const PARTS: usize = 8;
const BYTES: usize = 4 << 20;

#[derive(Debug, Default)]
pub struct Logs {
    parts: RefCell<Vec<(String, Vec<u8>)>>,
    changed: Cell<bool>,
}

impl Logs {
    pub fn parse(bytes: &[u8]) -> Option<Logs> {
        let v = json::parse(bytes).ok()?;
        if v.member("form")?.as_str()? != FORM {
            return None;
        }
        let one = |p: &Value| Some((p.member("name")?.as_str()?.to_string(), p.member("plain")?.as_str()?.as_bytes().to_vec()));
        Some(Logs { parts: RefCell::new(v.member("parts")?.as_arr()?.iter().map(one).collect::<Option<_>>()?), changed: Cell::new(false) })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let one = |(name, plain): &(String, Vec<u8>)| Value::Obj(vec![("name".into(), Value::Str(name.clone())), ("plain".into(), Value::Str(String::from_utf8_lossy(plain).into_owned()))]);
        json::canon_bytes(&Value::Obj(vec![("form".into(), Value::Str(FORM.into())), ("parts".into(), Value::Arr(self.parts.borrow().iter().map(one).collect()))]))
    }

    pub fn take_changed(&self) -> bool {
        self.changed.replace(false)
    }
}

impl Keep for Logs {
    fn load(&self, part: &str) -> Option<Vec<u8>> {
        self.parts.borrow().iter().find(|(n, _)| n == part).map(|(_, b)| b.clone())
    }

    fn save(&self, part: &str, plain: &[u8]) {
        let mut parts = self.parts.borrow_mut();
        parts.retain(|(n, _)| n != part);
        parts.push((part.to_string(), plain.to_vec()));
        while parts.len() > PARTS || (parts.len() > 1 && parts.iter().map(|(_, b)| b.len()).sum::<usize>() > BYTES) {
            parts.remove(0);
        }
        self.changed.set(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_kept_reads_back_and_the_oldest_leaves_first() {
        let l = Logs::default();
        assert!(!l.take_changed());
        for i in 0..PARTS + 2 {
            l.save(&format!("p{i}"), format!("{{\"n\":{i}}}").as_bytes());
        }
        l.save("p5", b"{}");
        assert!(l.take_changed() && !l.take_changed());
        let back = Logs::parse(&l.to_bytes()).expect("reads back");
        assert_eq!((back.load("p0"), back.load("p1"), back.load("p5"), back.load("p9")), (None, None, Some(b"{}".to_vec()), Some(b"{\"n\":9}".to_vec())), "victim: a browser that fills up with logs no one reads any more");
        l.save("big", &vec![b'x'; BYTES]);
        assert_eq!(l.parts.borrow().len(), 1);
        assert!(Logs::parse(b"{}").is_none() && Logs::parse(b"x").is_none());
    }
}
