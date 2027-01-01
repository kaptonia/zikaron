pub const BLOCK_MS_UNLISTED: u64 = 12_000;

pub const BLOCK_MS: [(u64, u64); 7] = [(1, 12_000), (11_155_111, 12_000), (42_161, 250), (10, 2_000), (8_453, 200), (11_155_420, 2_000), (84_532, 200)];

pub fn block_ms(chain_id: u64) -> u64 {
    BLOCK_MS.iter().find(|(c, _)| *c == chain_id).map_or(BLOCK_MS_UNLISTED, |(_, ms)| *ms)
}

pub fn blocks_in(chain_id: u64, ms: u64) -> u64 {
    (ms / block_ms(chain_id).max(1)).max(1)
}
