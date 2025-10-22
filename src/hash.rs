use sha2::{Digest, Sha256};

pub fn sha256_hex(n: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(n.to_string().as_bytes());
    let result = hasher.finalize();
    hex::encode(result)
}

pub fn ends_with_n_zeros(hex: &str, n: usize) -> bool {
    hex.ends_with(&"0".repeat(n))
}
