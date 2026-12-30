use crate::models::AppError;
use once_cell::sync::Lazy;
use regex::Regex;

static E164_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\+[1-9][0-9]{7,14}$").unwrap());
static DIGITS_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[^0-9+]").unwrap());

/// Normalizes a phone string into strict E.164 format (`+<digits>`).
pub fn normalize_e164(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("رقم الهاتف مطلوب".to_string()));
    }
    let cleaned = DIGITS_RE.replace_all(trimmed, "");
    let normalized = if cleaned.starts_with("00") {
        format!("+{}", &cleaned[2..])
    } else if cleaned.starts_with('+') {
        cleaned.into_owned()
    } else {
        format!("+{cleaned}")
    };

    if !E164_RE.is_match(&normalized) {
        return Err(AppError::Validation(
            "أدخل الرقم بالصيغة الدولية الصحيحة (مثال: +201012345678)".to_string(),
        ));
    }
    Ok(normalized)
}

/// Converts a WhatsApp user JID (e.g. `201012345678@s.whatsapp.net` or `201012345678:1@s.whatsapp.net`) into E.164.
/// Returns `None` for groups (`@g.us`), broadcasts, or newsletters.
pub fn jid_to_e164(jid: &str) -> Option<String> {
    let (user_part, server) = jid.split_once('@')?;
    if server != "s.whatsapp.net" {
        return None;
    }
    let phone_part = user_part.split(':').next()?;
    if phone_part.is_empty() || !phone_part.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    normalize_e164(&format!("+{phone_part}")).ok()
}

/// Converts an E.164 phone number to a standard WhatsApp user JID.
pub fn e164_to_jid(e164: &str) -> Result<String, AppError> {
    let normalized = normalize_e164(e164)?;
    Ok(format!("{}@s.whatsapp.net", &normalized[1..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_valid_numbers() {
        assert_eq!(normalize_e164("+20 101 234 5678").unwrap(), "+201012345678");
        assert_eq!(normalize_e164("00201012345678").unwrap(), "+201012345678");
        assert_eq!(normalize_e164("201012345678").unwrap(), "+201012345678");
    }

    #[test]
    fn test_normalize_rejects_invalid_inputs() {
        assert!(normalize_e164("abc").is_err());
        assert!(normalize_e164("123").is_err());
        assert!(normalize_e164("").is_err());
        assert!(normalize_e164("+01012345678").is_err());
    }

    #[test]
    fn test_jid_conversions() {
        assert_eq!(
            jid_to_e164("201012345678:12@s.whatsapp.net").as_deref(),
            Some("+201012345678")
        );
        assert_eq!(jid_to_e164("120363000@g.us"), None);
        assert_eq!(
            e164_to_jid("+201012345678").unwrap(),
            "201012345678@s.whatsapp.net"
        );
    }
}
