//! Parameter transpor HTTP JSON-RPC (Spesifikasi RPC v0.1 Bagian 1).

use zevrigo_primitives::params::Network;

/// Alamat bawaan server RPC: hanya lokal.
pub const DEFAULT_HOST: &str = "127.0.0.1";

/// Ukuran request maksimum dalam byte (1 MiB, cukup untuk blok 100_000 byte dalam hex).
pub const MAX_REQUEST_BYTES: u32 = 1_048_576;

/// Port bawaan server RPC: regtest 28_801 (satu-satunya jaringan di repo ini).
#[must_use]
pub const fn default_port(network: Network) -> u16 {
    match network {
        Network::Regtest => 28_801,
    }
}
