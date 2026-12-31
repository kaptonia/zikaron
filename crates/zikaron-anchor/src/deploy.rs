pub const CODE_HASH: &str = "0xfa97a1d9b22fab2b52f4e27c9a965b32734c40001b565ab365d05c887118f57d";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row {
    pub name: &'static str,
    pub chain_id: u64,
    pub registry: &'static str,
    pub from_block: u64,
    pub nodes: &'static [&'static str],
    pub log_indexes: &'static [&'static str],
    pub block_ms: u64,
}

pub const ROWS: [Row; 7] = [
    Row { name: "mainnet", chain_id: 1, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 26_087_229, nodes: &["https://rpc.mevblocker.io", "https://ethereum-rpc.publicnode.com", "https://1rpc.io/eth", "https://mainnet.gateway.tenderly.co"], log_indexes: &["https://logs.galeed.xyz/mainnet"], block_ms: 12_000 },
    Row { name: "sepolia", chain_id: 11_155_111, registry: "0xC29410B882c4C3b77e33659d2f06ac563e7B08a3", from_block: 11_715_660, nodes: &["https://rpc.sepolia.ethpandaops.io", "https://ethereum-sepolia-rpc.publicnode.com", "https://sepolia.drpc.org", "https://sepolia.gateway.tenderly.co"], log_indexes: &["https://logs.galeed.xyz/sepolia"], block_ms: 12_000 },
    Row { name: "arbitrum-one", chain_id: 42_161, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 511_445_184, nodes: &["https://arb1.arbitrum.io/rpc", "https://arbitrum.drpc.org", "https://arbitrum-one-rpc.publicnode.com", "https://arbitrum.gateway.tenderly.co"], log_indexes: &[], block_ms: 250 },
    Row { name: "op-mainnet", chain_id: 10, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 157_735_914, nodes: &["https://mainnet.optimism.io", "https://optimism-rpc.publicnode.com", "https://1rpc.io/op", "https://optimism.gateway.tenderly.co"], log_indexes: &["https://logs.galeed.xyz/optimism"], block_ms: 2_000 },
    Row { name: "base", chain_id: 8_453, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 52_140_621, nodes: &["https://mainnet.base.org", "https://base-rpc.publicnode.com", "https://1rpc.io/base", "https://base.gateway.tenderly.co"], log_indexes: &["https://logs.galeed.xyz/base"], block_ms: 200 },
    Row { name: "op-sepolia", chain_id: 11_155_420, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 52_436_763, nodes: &["https://sepolia.optimism.io", "https://optimism-sepolia-rpc.publicnode.com", "https://optimism-sepolia.drpc.org", "https://optimism-sepolia.gateway.tenderly.co"], log_indexes: &["https://logs.galeed.xyz/op-sepolia"], block_ms: 2_000 },
    Row { name: "base-sepolia", chain_id: 84_532, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 74_004_532, nodes: &["https://sepolia.base.org", "https://base-sepolia-rpc.publicnode.com", "https://84532.rpc.thirdweb.com", "https://base-sepolia.gateway.tenderly.co"], log_indexes: &["https://logs.galeed.xyz/base-sepolia"], block_ms: 200 },
];

pub const SHIPPED: [(u64, &[&str]); 12] = [
    (1, &["https://mainnet.gateway.tenderly.co", "https://rpc.flashbots.net"]),
    (1, &["https://mainnet.gateway.tenderly.co", "https://rpc.mevblocker.io"]),
    (1, &["https://mainnet.gateway.tenderly.co", "https://rpc.mevblocker.io", "https://eth.drpc.org"]),
    (11_155_111, &["https://sepolia.gateway.tenderly.co", "https://rpc.sepolia.ethpandaops.io"]),
    (11_155_111, &["https://sepolia.gateway.tenderly.co", "https://rpc.sepolia.ethpandaops.io", "https://sepolia.drpc.org"]),
    (42_161, &["https://arb1.arbitrum.io/rpc", "https://arbitrum.gateway.tenderly.co"]),
    (10, &["https://mainnet.optimism.io", "https://optimism.gateway.tenderly.co"]),
    (10, &["https://mainnet.optimism.io", "https://optimism.gateway.tenderly.co", "https://optimism.drpc.org"]),
    (8_453, &["https://mainnet.base.org", "https://base.gateway.tenderly.co", "https://base-rpc.publicnode.com"]),
    (11_155_420, &["https://sepolia.optimism.io", "https://optimism-sepolia.gateway.tenderly.co"]),
    (11_155_420, &["https://sepolia.optimism.io", "https://optimism-sepolia.gateway.tenderly.co", "https://optimism-sepolia.drpc.org"]),
    (84_532, &["https://sepolia.base.org", "https://base-sepolia.gateway.tenderly.co"]),
];

pub fn shipped(chain_id: u64, registry: &[u8; 20], nodes: &[String]) -> bool {
    preset_registry(chain_id, registry) && SHIPPED.iter().any(|(c, table)| *c == chain_id && nodes == *table)
}

pub const BLOCK_MS_UNLISTED: u64 = 12_000;

pub fn block_ms(chain_id: u64) -> u64 {
    ROWS.iter().find(|r| r.chain_id == chain_id).map_or(BLOCK_MS_UNLISTED, |r| r.block_ms)
}

pub fn blocks_in(chain_id: u64, ms: u64) -> u64 {
    (ms / block_ms(chain_id).max(1)).max(1)
}

fn public_node(url: &str) -> bool {
    crate::rest::of_lane(url).is_none() && zikaron_net::parse(url).is_some_and(|t| !zikaron_net::only_nearby(&t.host))
}

pub fn preset_in(chain_id: u64, table: &str) -> bool {
    ROWS.iter().any(|r| r.chain_id == chain_id) && table.split(' ').any(public_node)
}

pub fn preset_registry(chain_id: u64, registry: &[u8; 20]) -> bool {
    let hex = zikaron::hexfmt::encode(registry);
    ROWS.iter().any(|r| r.chain_id == chain_id && r.registry.eq_ignore_ascii_case(&hex))
}

pub fn preset_index(chain_id: u64, registry: &[u8; 20], url: &str) -> Option<&'static str> {
    let place = |u: &str| zikaron_net::place_key(u).trim_end_matches('/').to_string();
    let row = ROWS.iter().find(|r| r.chain_id == chain_id).filter(|_| preset_registry(chain_id, registry))?;
    row.log_indexes.iter().copied().find(|u| place(u) == place(url))
}

pub fn keeps_its_nodes(chain_id: u64, registry: &[u8; 20], nodes: &[String]) -> bool {
    preset_registry(chain_id, registry) && nodes.iter().any(|n| public_node(n))
}

pub fn deployed_at(chain_id: u64, at: &[u8; 20]) -> Option<u64> {
    let hex = zikaron::hexfmt::encode(at);
    let registry = ROWS.iter().filter(|r| r.chain_id == chain_id && r.registry.eq_ignore_ascii_case(&hex)).map(|r| r.from_block);
    let revocations = crate::revoke::row(chain_id).filter(|r| r.at.eq_ignore_ascii_case(&hex)).map(|r| r.from_block);
    let book = crate::book::ROWS.iter().filter(|(c, a, _)| *c == chain_id && a.eq_ignore_ascii_case(&hex)).map(|(_, _, b)| *b);
    registry.chain(revocations).chain(book).min()
}

pub fn logs_from(chain_id: u64, addresses: &[[u8; 20]], from: u64) -> u64 {
    let deployed: Option<Vec<u64>> = addresses.iter().map(|a| deployed_at(chain_id, a)).collect();
    deployed.and_then(|d| d.into_iter().min()).map_or(from, |d| from.max(d))
}

pub fn start_of(chain_id: u64, registry: &[u8; 20]) -> u64 {
    let hex = zikaron::hexfmt::encode(registry);
    ROWS.iter().find(|r| r.chain_id == chain_id && r.registry.eq_ignore_ascii_case(&hex)).map(|r| r.from_block).unwrap_or(0)
}
