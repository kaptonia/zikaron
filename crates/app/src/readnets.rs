use crate::fault::{classify, Fault, Known};
use crate::key::Address;
use crate::lang::Key;
use std::path::{Path, PathBuf};
use zikaron::json::{self, Value};

pub use zikaron_seal::readnets::{FILE, FORM};

const NAMES: [(u64, Key); 8] = [
    (1, Key::DeployMainnet),
    (10, Key::ChainOpMainnet),
    (8453, Key::ChainBase),
    (42161, Key::ChainArbitrumOne),
    (11_155_111, Key::DeploySepolia),
    (11_155_420, Key::ChainOpSepolia),
    (84_532, Key::ChainBaseSepolia),
    (421_614, Key::ChainArbitrumSepolia),
];

pub fn known_name(chain_id: u64) -> Option<Key> {
    NAMES.iter().find(|(c, _)| *c == chain_id).map(|(_, k)| *k)
}

pub struct Called {
    pub name: Option<String>,
    pub numbered: String,
}

impl Called {
    pub fn head(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.numbered)
    }

    pub fn sub(&self) -> &str {
        if self.name.is_some() { &self.numbered } else { "" }
    }

    pub fn whole(&self) -> String {
        match &self.name {
            Some(n) => format!("{n} \u{b7} {}", self.numbered),
            None => self.numbered.clone(),
        }
    }
}

pub fn called(chain_id: u64, typed: Option<&str>) -> Called {
    let name = match (known_name(chain_id), typed.map(str::trim).filter(|t| !t.is_empty())) {
        (Some(k), _) => Some(crate::lang::t(k).to_string()),
        (None, Some(t)) => Some(t.to_string()),
        (None, None) => None,
    };
    Called { name, numbered: crate::lang::fill1(Key::ChainNumbered, &chain_id.to_string()) }
}

pub fn chain_name(chain_id: u64, typed: Option<&str>) -> String {
    called(chain_id, typed).head().to_string()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Net {
    pub chain_id: u64,
    pub registry: Address,
    pub from_block: u64,
    pub nodes: Vec<String>,
    pub name: Option<String>,
    pub sites: zikaron_anchor::revoke::Sites,
}

impl Net {
    pub fn of(c: &zikaron_seal::ground::Chain, g: &zikaron_seal::ground::Ground) -> Net {
        Net { chain_id: c.chain_id, registry: Address(c.registry), from_block: c.from_block, nodes: crate::chainx::chain_nodes(g, c.chain_id), name: c.name.clone(), sites: crate::chainx::sites_of(Some(c), c.chain_id) }
    }

    pub fn name(&self) -> String {
        chain_name(self.chain_id, self.name.as_deref())
    }

    pub fn is(&self, chain_id: u64, registry: &Address) -> bool {
        self.chain_id == chain_id && self.registry == *registry
    }

    pub fn endpoints(&self) -> Vec<crate::chainx::Endpoint> {
        self.nodes.iter().map(|u| crate::chainx::Endpoint::at(self.chain_id, u.as_str())).collect()
    }

    fn value(&self) -> Value {
        let mut m = vec![
            ("chainId".to_string(), Value::Int(self.chain_id)),
            ("fromBlock".to_string(), Value::Int(self.from_block)),
        ];
        if let Some(n) = &self.name {
            m.push(("name".to_string(), Value::Str(n.clone())));
        }
        m.push(("nodes".to_string(), Value::Arr(self.nodes.iter().map(|u| Value::Str(u.clone())).collect())));
        m.push(("registry".to_string(), Value::Str(self.registry.hex())));
        Value::Obj(m)
    }
}

pub fn sites_in(main: Option<&crate::auditx::Ground>, nets: &[Net], chain: u64) -> zikaron_anchor::revoke::Sites {
    match nets.iter().find(|n| n.chain_id == chain) {
        Some(n) => n.sites,
        None => main.map_or_else(|| zikaron_anchor::revoke::Sites::table(chain), |g| g.sites_of(chain)),
    }
}

pub fn all_endpoints(main: &[crate::chainx::Endpoint], nets: &[Net]) -> Vec<crate::chainx::Endpoint> {
    main.iter().cloned().chain(nets.iter().flat_map(Net::endpoints)).collect()
}

pub fn path_in(machine: &Path) -> PathBuf {
    zikaron_seal::readnets::path_in(machine)
}

pub fn bytes_of(nets: &[Net]) -> Vec<u8> {
    json::canon_bytes(&Value::Obj(vec![
        ("form".to_string(), Value::Str(FORM.to_string())),
        ("networks".to_string(), Value::Arr(nets.iter().map(Net::value).collect())),
    ]))
}

pub fn read(machine: &Path) -> Result<Vec<Net>, Fault> {
    let p = path_in(machine);
    let bytes = match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(classify(&e, &p.display().to_string())),
    };
    from_bytes(&bytes, &p.display().to_string())
}

pub fn from_bytes(bytes: &[u8], said: &str) -> Result<Vec<Net>, Fault> {
    let rows = zikaron_seal::readnets::parse(bytes).map_err(|w| match w.as_str() {
        "form" | "networks" => Fault::known(Known::SettingsShape, crate::lang::both_of(|| said.to_string())),
        _ => Fault::known(Known::SettingsShape, crate::lang::both_of(|| format!("{said}: {w}"))),
    })?;
    Ok(rows.into_iter().map(|r| Net { chain_id: r.chain_id, registry: Address(r.registry), from_block: r.from_block, nodes: r.nodes, name: r.name, sites: zikaron_anchor::revoke::Sites::table(r.chain_id) }).collect())
}

pub fn write(machine: &Path, nets: &[Net]) -> Result<(), Fault> {
    if nets.is_empty() {
        let p = path_in(machine);
        return match std::fs::remove_file(&p) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(classify(&e, &p.display().to_string())),
        };
    }
    crate::home::put_at(machine, FILE, &bytes_of(nets))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn net(chain_id: u64, registry: u8, nodes: &[&str]) -> Net {
        Net { chain_id, registry: Address([registry; 20]), from_block: 0, nodes: nodes.iter().map(|u| u.to_string()).collect(), name: None, sites: zikaron_anchor::revoke::Sites::table(chain_id) }
    }

    #[test]
    fn others_notices_are_read_through_the_main_and_every_watched_chain() {
        let main = vec![crate::chainx::Endpoint::at(1, "https://main.example")];
        let nets = vec![net(11_155_111, 0x11, &["https://a.example", "https://b.example"]), net(10, 0x22, &["https://c.example"])];
        let got: Vec<(u64, String)> = all_endpoints(&main, &nets).iter().map(|e| (e.chain, e.url.said())).collect();
        let want: Vec<(u64, String)> = [(1, "https://main.example"), (11_155_111, "https://a.example"), (11_155_111, "https://b.example"), (10, "https://c.example")].iter().map(|(c, u)| (*c, crate::chainx::Endpoint::at(*c, *u).url.said())).collect();
        assert_eq!(got, want);
        assert_eq!(all_endpoints(&main, &[]).len(), 1, "no watched chain: the main network's nodes alone");
    }

    #[test]
    fn an_old_machine_table_reads_back_what_it_wrote_and_an_empty_one_is_no_file() {
        let dir = std::env::temp_dir().join(format!("zk-readnets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let rows = vec![net(42161, 0x19, &["https://a.example", "https://b.example"]), Net { name: Some("私链".into()), ..net(31337, 0x0d, &["http://127.0.0.1:8545"]) }];
        write(&dir, &rows).unwrap();
        assert_eq!(read(&dir).unwrap(), rows);
        assert_eq!(from_bytes(&bytes_of(&rows), "x").unwrap(), rows);
        write(&dir, &[]).unwrap();
        assert!(!path_in(&dir).exists(), "表空即无档");
        assert_eq!(read(&dir).unwrap(), Vec::new());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
