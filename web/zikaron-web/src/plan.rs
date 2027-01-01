use zikaron::json::{self, Value};

pub const KEY: &str = "web-plan";
pub const FORM: &str = "zikaron-web/plan/1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Account { platform: String, handle: String },
    Bind { consent: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan(pub Vec<Row>);

impl Plan {
    pub fn to_bytes(&self) -> Vec<u8> {
        let s = |x: &str| Value::Str(x.to_string());
        let rows = self
            .0
            .iter()
            .map(|r| match r {
                Row::Account { platform, handle } => Value::Obj(vec![("handle".into(), s(handle)), ("kind".into(), s("account")), ("platform".into(), s(platform))]),
                Row::Bind { consent } => Value::Obj(vec![("consent".into(), s(consent)), ("kind".into(), s("bind"))]),
            })
            .collect();
        json::canon_bytes(&Value::Obj(vec![("form".into(), s(FORM)), ("rows".into(), Value::Arr(rows))]))
    }

    pub fn parse(bytes: &[u8]) -> Option<Plan> {
        let v = json::parse(bytes).ok()?;
        if v.member("form")?.as_str()? != FORM {
            return None;
        }
        let text = |r: &Value, k: &str| r.member(k).and_then(Value::as_str).map(str::to_string);
        v.member("rows")?
            .as_arr()?
            .iter()
            .map(|r| match r.member("kind")?.as_str()? {
                "account" => Some(Row::Account { platform: text(r, "platform")?, handle: text(r, "handle")? }),
                "bind" => Some(Row::Bind { consent: text(r, "consent")? }),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .map(Plan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_agreed_to_reads_back_in_order() {
        let p = Plan(vec![Row::Account { platform: "web".into(), handle: "a:b c".into() }, Row::Bind { consent: "zikaron-consent:x".into() }, Row::Account { platform: "x".into(), handle: "y".into() }]);
        assert_eq!(Plan::parse(&p.to_bytes()), Some(p), "victim: one whose links wait for the home chain and are gone after a reload");
        assert_eq!(Plan::parse(&Plan::default().to_bytes()), Some(Plan::default()));
        for bad in ["", "{}", r#"{"form":"zikaron-web/plan/2","rows":[]}"#, r#"{"form":"zikaron-web/plan/1","rows":[{"kind":"home"}]}"#, r#"{"form":"zikaron-web/plan/1","rows":[{"handle":"y","kind":"account"}]}"#] {
            assert_eq!(Plan::parse(bad.as_bytes()), None, "{bad}");
        }
    }
}
