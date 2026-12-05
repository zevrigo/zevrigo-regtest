use std::cell::Cell;

use zevrigo_pow::{RandomxVerifier, key_height, mine_regtest};
use zevrigo_primitives::{BlockHeight, Hash32, Header};

use super::{RandomxHasher, randomx_hasher, randomx_key_height};
use crate::chain_params::ChainParams;
use crate::difficulty::decode_compact;
use crate::validation::{BlockError, check_header_context_free, check_header_pow};

/// `pow_limit` dan target genesis regtest.
const LIMIT: u32 = 0x207f_ffff;

/// Penghitung uji: selalu mengembalikan `hash`, dan mencatat kunci terakhir yang diminta.
struct Fixed {
    hash: Option<Hash32>,
    seen: Cell<Option<Hash32>>,
}

impl Fixed {
    fn new(hash: Option<Hash32>) -> Self {
        Self {
            hash,
            seen: Cell::new(None),
        }
    }
}

impl RandomxHasher for Fixed {
    fn randomx_hash(&self, key: &Hash32, _header: &Header) -> Option<Hash32> {
        self.seen.set(Some(*key));
        self.hash
    }
}

fn header(target: u32, nonce: u64) -> Header {
    Header::new(
        BlockHeight::new(1),
        Hash32::from_bytes([0x11; 32]),
        Hash32::from_bytes([0x22; 32]),
        1_800_000_000,
        target,
        nonce,
    )
}

#[test]
fn key_height_is_the_pow_rule() {
    for height in [0_u64, 2_048, 2_112, 2_113, 4_161, u64::MAX] {
        let height = BlockHeight::new(height);
        assert_eq!(randomx_key_height(height), key_height(height));
    }
    assert_eq!(
        randomx_key_height(BlockHeight::new(2_113)),
        BlockHeight::new(2_048)
    );
}

#[test]
fn regtest_ignores_key_and_hasher() {
    let regtest = ChainParams::regtest().unwrap();
    let mined = mine_regtest(&header(LIMIT, 0), &regtest.pow_limit(), 64).unwrap();
    let high = Fixed::new(Some(Hash32::from_bytes([0xff; 32])));
    assert_eq!(
        check_header_pow(&mined, &regtest, &Hash32::ZERO, Some(&high)),
        Ok(())
    );
    assert_eq!(high.seen.get(), None);
    assert_eq!(check_header_context_free(&mined, &regtest), Ok(()));
}

#[test]
fn regtest_service_hash_matches_verifier() {
    // Layanan RandomX sungguhan (dipakai testnet/mainnet di proyek penuh) tetap dapat dipakai untuk
    // menghitung hash; regtest sendiri tidak memakainya untuk validasi (lihat `regtest_ignores_key_and_hasher`).
    let hasher = randomx_hasher().unwrap();
    let shared: &dyn RandomxHasher = hasher.as_ref();
    let key = Hash32::from_bytes([0x33; 32]);
    let verifier = RandomxVerifier::new(key).unwrap();
    let candidate = header(LIMIT, 0);
    let expected = verifier.hash(&candidate).unwrap();
    assert_eq!(shared.randomx_hash(&key, &candidate), Some(expected));
    assert_eq!(
        BlockError::PowHashFailed.to_string(),
        "hash PoW RandomX gagal dihitung"
    );
    let _ = decode_compact(LIMIT);
}
