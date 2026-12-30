use rand::Rng;

const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Generates a compact human-readable approval short code (e.g. `#A48K`).
pub fn generate_short_code() -> String {
    let mut rng = rand::thread_rng();
    let letter = ALPHABET[rng.gen_range(0..24)] as char;
    let num = rng.gen_range(100..=999);
    format!("#{letter}{num}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_short_code_format() {
        let code = generate_short_code();
        assert!(code.starts_with('#'));
        assert_eq!(code.len(), 5);
    }
}
