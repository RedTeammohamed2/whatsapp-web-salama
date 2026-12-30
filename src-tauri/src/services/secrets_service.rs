use crate::models::{AiProviderKind, ApiKeyStatus, AppError};
use keyring::Entry;

const KEYRING_SERVICE: &str = "com.salama.wa";

/// Stores and retrieves AI API keys exclusively via the OS Credential Manager (zero plaintext DB storage).
#[derive(Clone, Default)]
pub struct SecretsService;

impl SecretsService {
    pub fn new() -> Self {
        Self
    }

    pub fn set_api_key(&self, provider: AiProviderKind, key: &str) -> Result<(), AppError> {
        let trimmed = key.trim();
        if trimmed.len() < 10 {
            return Err(AppError::Validation(
                "مفتاح الـ API قصير جداً أو غير صالح".to_string(),
            ));
        }
        let entry = Entry::new(KEYRING_SERVICE, provider.keyring_account())
            .map_err(|e| AppError::Keyring(e.to_string()))?;
        entry
            .set_password(trimmed)
            .map_err(|e| AppError::Keyring(e.to_string()))?;
        Ok(())
    }

    pub fn get_api_key(&self, provider: AiProviderKind) -> Result<String, AppError> {
        let entry = Entry::new(KEYRING_SERVICE, provider.keyring_account())
            .map_err(|e| AppError::Keyring(e.to_string()))?;
        entry.get_password().map_err(|e| match e {
            keyring::Error::NoEntry => AppError::MissingSecret(provider.as_str().to_string()),
            other => AppError::Keyring(other.to_string()),
        })
    }

    pub fn get_status(&self, provider: AiProviderKind) -> ApiKeyStatus {
        match self.get_api_key(provider) {
            Ok(secret) => ApiKeyStatus {
                provider: provider.as_str().to_string(),
                configured: true,
                masked_key: Some(mask_secret(&secret)),
            },
            Err(_) => ApiKeyStatus {
                provider: provider.as_str().to_string(),
                configured: false,
                masked_key: None,
            },
        }
    }

    pub fn delete_api_key(&self, provider: AiProviderKind) -> Result<(), AppError> {
        let entry = Entry::new(KEYRING_SERVICE, provider.keyring_account())
            .map_err(|e| AppError::Keyring(e.to_string()))?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(other) => Err(AppError::Keyring(other.to_string())),
        }
    }
}

/// Masks a secret leaving only the last 4 characters visible.
pub fn mask_secret(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 4 {
        return "••••••••".to_string();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("••••••••{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mask_secret() {
        assert_eq!(mask_secret("AIzaSyD1234567890"), "••••••••7890");
        assert_eq!(mask_secret("abc"), "••••••••");
    }
}
