//! Phase 2.3: Zero-Lag Privacy Shield on the Gaming PC.
//!
//! Matches window executables and titles against built-in + user-supplied sensitive patterns
//! (banking, password managers, 2FA/TOTP, Steam keys, Discord DMs, `.env`/credentials) so
//! regions are masked `#070B12` *before* frames ever leave the Gaming PC.

use serde::{Deserialize, Serialize};

const DEFAULT_PRIVATE_EXES: &[&str] = &[
    "1password.exe",
    "bitwarden.exe",
    "keepass.exe",
    "keepassxc.exe",
    "dashlane.exe",
    "lastpass.exe",
    "authy.exe",
    "winauth.exe",
];

const DEFAULT_PRIVATE_KEYWORDS: &[&str] = &[
    "password",
    "รหัสผ่าน",
    "otp",
    "2fa",
    "authenticator",
    "private key",
    "seed phrase",
    "recovery code",
    "steam wallet",
    "activate a product",
    "credit card",
    "บัตรเครดิต",
    "internet banking",
    "k plus",
    "scb easy",
    "krungthai",
    ".env",
    "api_key",
    "access_token",
    "direct message",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyShieldConfig {
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default = "yes")]
    pub auto_detect_sensitive: bool,
    #[serde(default)]
    pub custom_keywords: Vec<String>,
}

fn yes() -> bool {
    true
}

impl Default for PrivacyShieldConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            auto_detect_sensitive: true,
            custom_keywords: Vec::new(),
        }
    }
}

/// Returns `Some(reason)` if the window must be shielded before capture leaves the Gaming PC.
pub fn match_sensitive_window(
    cfg: &PrivacyShieldConfig,
    exe_name: &str,
    window_title: &str,
) -> Option<String> {
    if !cfg.enabled || !cfg.auto_detect_sensitive {
        return None;
    }
    let exe_low = exe_name.trim().to_ascii_lowercase();
    if DEFAULT_PRIVATE_EXES.iter().any(|p| exe_low == *p) {
        return Some(format!("sensitive_app:{exe_low}"));
    }
    let title_low = window_title.trim().to_lowercase();
    if title_low.is_empty() {
        return None;
    }
    for kw in DEFAULT_PRIVATE_KEYWORDS {
        if title_low.contains(kw) {
            return Some(format!("keyword:{kw}"));
        }
    }
    for kw in &cfg.custom_keywords {
        let clean = kw.trim().to_lowercase();
        if !clean.is_empty() && title_low.contains(&clean) {
            return Some(format!("custom:{clean}"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shields_password_managers_banking_and_custom_keywords() {
        let mut cfg = PrivacyShieldConfig::default();
        assert!(match_sensitive_window(&cfg, "Bitwarden.exe", "Vault").is_some());
        assert!(match_sensitive_window(&cfg, "chrome.exe", "Sign in - Enter Password").is_some());
        assert!(match_sensitive_window(&cfg, "chrome.exe", "กรอกรหัสผ่าน SCB EASY").is_some());
        assert!(match_sensitive_window(&cfg, "code.exe", ".env - Visual Studio Code").is_some());
        assert!(match_sensitive_window(&cfg, "steam.exe", "Activate a Product on Steam").is_some());
        assert!(match_sensitive_window(&cfg, "valorant.exe", "VALORANT").is_none());

        cfg.custom_keywords.push("my-secret-tab".into());
        assert!(match_sensitive_window(&cfg, "msedge.exe", "My-Secret-Tab - Edge").is_some());

        cfg.enabled = false;
        assert!(match_sensitive_window(&cfg, "Bitwarden.exe", "Password").is_none());
    }
}
