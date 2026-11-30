use zikaron::json::Value;
use crate::chainx::NoticeUnread as Unread;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notes {
    pub per: Vec<Option<Value>>,
    pub said: Vec<Option<String>>,
}

pub fn said(u: &Unread) -> String {
    match u {
        Unread::NoVenue => crate::lang::t(crate::lang::Key::NoticesNoVenue).to_string(),
        Unread::NoNode => crate::lang::t(crate::lang::Key::NoticesNoNode).to_string(),
        Unread::Contract(g) => format!("{} ({})", crate::lang::t(crate::lang::Key::NoticesContract), g.code()),
        Unread::Book => crate::lang::t(crate::lang::Key::NoticesBook).to_string(),
        Unread::Trouble(t) => crate::fault::Fault::from(t.clone()).evidence(),
    }
}

pub fn for_grants(grants: &[&[u8]], eps: &[crate::chainx::Endpoint], sites: &dyn Fn(u64) -> zikaron_anchor::revoke::Sites) -> Notes {
    let chains: Vec<Option<u64>> = grants.iter().map(|g| zikaron_glue::notices::chain_of(g)).collect();
    let mut wanted: Vec<u64> = chains.iter().flatten().copied().collect();
    wanted.sort_unstable();
    wanted.dedup();
    let on_chain = |c: u64| -> Vec<Vec<u8>> { grants.iter().zip(&chains).filter(|(_, x)| **x == Some(c)).map(|(g, _)| g.to_vec()).collect() };
    let each: Vec<zikaron_anchor::endpoints::Each<(Vec<crate::chainx::Endpoint>, zikaron_anchor::revoke::Sites, Vec<Vec<u8>>)>> = wanted.iter().map(|c| zikaron_anchor::endpoints::Each::new(*c, (eps.to_vec(), sites(*c), on_chain(*c)), None)).collect();
    let read: Vec<(u64, Result<Value, String>)> = zikaron_anchor::endpoints::each_chain(each, |chain, (eps, sites, on): (Vec<crate::chainx::Endpoint>, zikaron_anchor::revoke::Sites, Vec<Vec<u8>>)| crate::chainx::notices(&eps, chain, sites, &on.iter().map(Vec::as_slice).collect::<Vec<_>>()).map(|r| r.value).map_err(|u| format!("{} {chain}: {}", crate::lang::t(crate::lang::Key::NoticesUnread), said(&u))), |_, _| {})
        .into_iter()
        .map(|(chain, got)| {
            let r = match got {
                zikaron_anchor::endpoints::Got::Read(v) => Ok(v),
                zikaron_anchor::endpoints::Got::Failed(w) => Err(w),
                zikaron_anchor::endpoints::Got::Late | zikaron_anchor::endpoints::Got::Lost => Err(format!("{} {chain}: {}", crate::lang::t(crate::lang::Key::NoticesUnread), crate::chainx::late(chain).evidence())),
            };
            (chain, r)
        })
        .collect();
    let mut notes = Notes::default();
    for chain in chains {
        let got = chain.and_then(|c| read.iter().find(|(x, _)| *x == c).map(|(_, v)| v.clone()));
        notes.per.push(got.clone().and_then(Result::ok));
        notes.said.push(got.and_then(Result::err));
    }
    notes
}

pub fn basis_line(n: &Value) -> String {
    let Some(b) = n.member("basis") else { return String::new() };
    let int = |k: &str| b.member(k).and_then(Value::as_int).map(|x| x.to_string()).unwrap_or_default();
    let text = |k: &str| b.member(k).and_then(Value::as_str).unwrap_or_default().to_string();
    format!("{} \u{b7} {} \u{b7} {}\u{2013}{} \u{b7} {} \u{b7} {}", int("chainId"), text("revocationContract"), int("fromBlock"), int("toBlock"), text("book"), int("bookFromBlock"))
}
