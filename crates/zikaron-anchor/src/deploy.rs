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

pub const ROWS: [Row; 5] = [
    Row { name: "mainnet", chain_id: 1, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 26_087_229, nodes: &["https://mainnet.gateway.tenderly.co", "https://rpc.mevblocker.io"], log_indexes: &["https://logs.galeed.xyz/mainnet"], block_ms: 12_000 },
    Row { name: "sepolia", chain_id: 11_155_111, registry: "0xC29410B882c4C3b77e33659d2f06ac563e7B08a3", from_block: 11_715_660, nodes: &["https://sepolia.gateway.tenderly.co", "https://rpc.sepolia.ethpandaops.io"], log_indexes: &["https://logs.galeed.xyz/sepolia"], block_ms: 12_000 },
    Row { name: "arbitrum-one", chain_id: 42_161, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 511_445_184, nodes: &["https://arb1.arbitrum.io/rpc", "https://arbitrum.gateway.tenderly.co"], log_indexes: &[], block_ms: 250 },
    Row { name: "op-mainnet", chain_id: 10, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 157_735_914, nodes: &["https://mainnet.optimism.io", "https://optimism.gateway.tenderly.co"], log_indexes: &["https://logs.galeed.xyz/optimism"], block_ms: 2_000 },
    Row { name: "op-sepolia", chain_id: 11_155_420, registry: "0x36Ea8A857a5FE813429d4D9947000C644A88809A", from_block: 52_436_763, nodes: &["https://sepolia.optimism.io", "https://optimism-sepolia.gateway.tenderly.co"], log_indexes: &["https://logs.galeed.xyz/op-sepolia"], block_ms: 2_000 },
];

pub const BLOCK_MS_UNLISTED: u64 = 12_000;

pub fn block_ms(chain_id: u64) -> u64 {
    ROWS.iter().find(|r| r.chain_id == chain_id).map_or(BLOCK_MS_UNLISTED, |r| r.block_ms)
}

pub fn blocks_in(chain_id: u64, ms: u64) -> u64 {
    (ms / block_ms(chain_id).max(1)).max(1)
}

pub fn preset_in(chain_id: u64, table: &str) -> bool {
    ROWS.iter().any(|r| r.chain_id == chain_id && r.nodes.iter().any(|n| table.split(' ').any(|p| !p.is_empty() && p == crate::endpoints::place_of(n))))
}

pub fn preset_registry(chain_id: u64, registry: &[u8; 20]) -> bool {
    let hex = zikaron::hexfmt::encode(registry);
    ROWS.iter().any(|r| r.chain_id == chain_id && r.registry.eq_ignore_ascii_case(&hex))
}

pub fn keeps_its_nodes(chain_id: u64, registry: &[u8; 20], nodes: &[String]) -> bool {
    let hex = zikaron::hexfmt::encode(registry);
    ROWS.iter().any(|r| r.chain_id == chain_id && r.registry.eq_ignore_ascii_case(&hex) && nodes.iter().any(|n| r.nodes.contains(&n.as_str())))
}

pub fn start_of(chain_id: u64, registry: &[u8; 20]) -> u64 {
    let hex = zikaron::hexfmt::encode(registry);
    ROWS.iter().find(|r| r.chain_id == chain_id && r.registry.eq_ignore_ascii_case(&hex)).map(|r| r.from_block).unwrap_or(0)
}
