pub mod keccak;

use std::fmt::Write;

pub fn selector(signature: &str) -> [u8; 4] {
    let digest = keccak::keccak256(signature.as_bytes());
    [digest[0], digest[1], digest[2], digest[3]]
}

pub fn selector_hex(signature: &str) -> String {
    let bytes = selector(signature);
    let mut out = String::with_capacity(8);
    for byte in bytes {
        let _ = write!(&mut out, "{:02x}", byte);
    }
    out
}
