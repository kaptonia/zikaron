use crate::deploy;
use crate::say::{obj, text};
use zikaron::json::Value;
use zikaron_ledger::face::Consent;
use zikaron_webread::wire::W;
use zikaron_webread::Table;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Site {
    pub chain: u64,
    pub chain_name: String,
    pub nodes: Vec<String>,
    pub indexes: Vec<String>,
    pub app: Option<String>,
    pub quick: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do {
    Identity,
    Link,
    Record,
}

impl Do {
    fn of(w: &str) -> Option<Do> {
        [Do::Identity, Do::Link, Do::Record].into_iter().find(|d| d.word() == w)
    }

    pub fn word(self) -> &'static str {
        match self {
            Do::Identity => "identity",
            Do::Link => "link",
            Do::Record => "record",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub act: Do,
    pub reference: Option<String>,
    pub back: String,
    pub accounts: Vec<(String, String)>,
    pub consents: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    None,
    Unread,
    Task(Task),
}

fn texts(v: Option<&W>) -> Option<Vec<String>> {
    v?.as_arr()?.iter().map(|x| x.as_str().map(str::to_string)).collect()
}

impl Site {
    pub fn read(v: &W, quick: bool) -> Option<Site> {
        let chain = v.member("chain")?;
        Some(Site {
            chain: chain.member("id")?.as_u64()?,
            chain_name: chain.member("name")?.as_str()?.to_string(),
            nodes: texts(chain.member("rpc"))?,
            indexes: texts(v.member("logIndex")).unwrap_or_default(),
            app: v.member("app").and_then(W::as_str).map(str::to_string),
            quick,
        })
    }

    pub fn row(&self) -> Option<deploy::Row> {
        deploy::row(self.chain)
    }

    pub fn table(&self) -> Table {
        let indexes = if self.nodes.iter().any(|n| deploy::public(n)) { self.indexes.clone() } else { Vec::new() };
        let deployed = self.row().map(|r| r.deployed()).unwrap_or_default();
        Table { chain: self.chain, nodes: self.nodes.clone(), indexes, deployed }
    }
}

impl Entry {
    pub fn read(v: Option<&W>) -> Entry {
        let Some(v) = v.filter(|v| !v.is_null()) else { return Entry::None };
        Entry::task(v).map_or(Entry::Unread, Entry::Task)
    }

    fn task(v: &W) -> Option<Task> {
        let act = Do::of(v.member("do")?.as_str()?)?;
        let accounts = texts(v.member("accounts")).unwrap_or_default().iter().map(|line| line.split_once(':').filter(|(p, _)| !p.is_empty()).map(|(p, h)| (p.to_string(), h.to_string()))).collect::<Option<Vec<_>>>()?;
        let consents = texts(v.member("consents")).unwrap_or_default();
        if consents.iter().any(|c| Consent::parse(c).is_err()) {
            return None;
        }
        let back = v.member("back").and_then(W::as_str).filter(|b| ["ok", "none", "refused"].contains(b))?.to_string();
        Some(Task { act, reference: v.member("ref").and_then(W::as_str).filter(|r| !r.is_empty()).map(str::to_string), back, accounts, consents })
    }
}

impl Task {
    pub fn value(&self) -> Value {
        obj(vec![("do", text(self.act.word())), ("ref", text(self.reference.clone().unwrap_or_default())), ("back", text(self.back.clone()))])
    }

    pub fn screen(&self) -> &'static str {
        match self.act {
            Do::Identity => "site-share",
            Do::Link => "link-form",
            Do::Record => "record",
        }
    }
}
