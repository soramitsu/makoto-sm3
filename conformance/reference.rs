//! Produce the RustCrypto 0.5.0 digest of each complete prefix and split update.
use sm3::{Digest, Sm3};
fn main() {
    let bytes: Vec<u8> = (0..257).map(|i| (i * 17 + 3) as u8).collect();
    for n in 0..=bytes.len() {
        let split = n / 3;
        let digest = Sm3::new()
            .chain_update(&bytes[..split])
            .chain_update(&bytes[split..n])
            .finalize();
        println!(
            "{}",
            digest
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}
