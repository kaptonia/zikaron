use zikaron::hexfmt;
use zikaron_webread::address;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: &'static str,
    pub chain: u64,
    pub registry: &'static str,
    pub from_block: u64,
    pub revocations: &'static str,
    pub revocations_from: u64,
    pub book: &'static str,
    pub book_from: u64,
}

pub const REGISTRY_CODE: &str = "0xfa97a1d9b22fab2b52f4e27c9a965b32734c40001b565ab365d05c887118f57d";

pub const BOOK_CODE: &str = "0xdb3293b42187b8b7270e62d5eaafee45af02c9caf3a0c8fe376cb4195f2f6aca";

pub const REVOCATIONS_CODE: &str = "0x07a2fef228662aa2adc0a273a304ac4372898138ee1a8a8531760207988ddec2";

pub const ROWS: [Row; 2] = [
    Row {
        name: "mainnet",
        chain: 1,
        registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A",
        from_block: 26_087_229,
        revocations: "0x0Af771f809358FcC2afd13Bdff98fb7cd6c9Fe42",
        revocations_from: 26_387_028,
        book: "0x3db7c505dd25361f1a66f6c5bd96b48df27f668c",
        book_from: 26_387_027,
    },
    Row {
        name: "sepolia",
        chain: 11_155_111,
        registry: "0xC29410B882c4C3b77e33659d2f06ac563e7B08a3",
        from_block: 11_715_660,
        revocations: "0x506E536d4b463f48BB053Fe7C3DF265BC21B02Fe",
        revocations_from: 12_101_379,
        book: "0x3db7c505dd25361f1a66f6c5bd96b48df27f668c",
        book_from: 11_998_635,
    },
];

fn at(hex: &str) -> [u8; 20] {
    hexfmt::decode(hex).and_then(|b| b.try_into().ok()).unwrap_or_default()
}

impl Row {
    pub fn registry_at(&self) -> [u8; 20] {
        at(self.registry)
    }

    pub fn book_at(&self) -> [u8; 20] {
        at(self.book)
    }

    pub fn revocations_at(&self) -> [u8; 20] {
        at(self.revocations)
    }

    pub fn registries(&self) -> Vec<[u8; 20]> {
        let mut out = vec![self.registry_at(), at(self.revocations)];
        out.sort();
        out
    }

    pub fn deployed(&self) -> Vec<([u8; 20], u64)> {
        vec![(self.registry_at(), self.from_block), (at(self.revocations), self.revocations_from), (self.book_at(), self.book_from)]
    }
}

pub fn row(chain: u64) -> Option<Row> {
    ROWS.into_iter().find(|r| r.chain == chain)
}

pub fn host_of(url: &str) -> String {
    address::parse(url).map(|t| t.host).unwrap_or_else(|| address::sayable(url))
}

pub fn public(url: &str) -> bool {
    address::parse(url).is_some_and(|t| !nearby(&t.host))
}

pub fn nearby(host: &str) -> bool {
    let h = host.trim().trim_end_matches('.').to_ascii_lowercase();
    let h = h.strip_prefix('[').and_then(|x| x.strip_suffix(']')).unwrap_or(&h);
    let h = h.split('%').next().unwrap_or(h);
    match h.parse::<std::net::IpAddr>().map(|a| a.to_canonical()) {
        Ok(std::net::IpAddr::V4(a)) => a.is_loopback() || a.is_unspecified() || a.is_private() || a.is_link_local() || (a.octets()[0] == 100 && a.octets()[1] & 0xc0 == 64),
        Ok(std::net::IpAddr::V6(a)) => a.is_loopback() || a.is_unspecified() || a.segments()[0] & 0xffc0 == 0xfe80 || a.segments()[0] & 0xfe00 == 0xfc00,
        Err(_) => !h.contains('.') || [".localhost", ".local", ".internal", ".lan", ".home.arpa"].iter().any(|end| h.ends_with(end)),
    }
}
