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

fn contains_ascii_word(haystack: &str, needle: &str) -> bool {
    let h = haystack.as_bytes();
    let n = needle.as_bytes();
    if n.is_empty() || h.len() < n.len() {
        return false;
    }
    let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let mut start = 0usize;
    while let Some(rel) = haystack[start..].find(needle) {
        let i = start + rel;
        let end = i + n.len();
        let left_ok = i == 0 || !is_word(h[i - 1]);
        let right_ok = end == h.len() || !is_word(h[end]);
        // Extra guard against "4k plus" / "8k plus" / ".environment".
        let kplus_fp = needle == "k plus" && i > 0 && h[i - 1].is_ascii_digit();
        let env_fp = needle == ".env" && end < h.len() && h[end].is_ascii_alphanumeric();
        if left_ok && right_ok && !kplus_fp && !env_fp {
            return true;
        }
        start = i + 1;
        if start >= h.len() {
            break;
        }
    }
    false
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
        let hit = if kw.is_ascii() {
            contains_ascii_word(&title_low, kw)
        } else {
            title_low.contains(kw)
        };
        if hit {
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
        assert!(match_sensitive_window(&cfg, "Bitwarden.exe", "").is_some());
        assert!(match_sensitive_window(&cfg, "chrome.exe", "Sign in - Enter Password").is_some());
        assert!(match_sensitive_window(&cfg, "chrome.exe", "กรอกรหัสผ่าน SCB EASY").is_some());
        assert!(match_sensitive_window(&cfg, "code.exe", ".env - Visual Studio Code").is_some());
        assert!(match_sensitive_window(&cfg, "steam.exe", "Activate a Product on Steam").is_some());
        assert!(match_sensitive_window(&cfg, "valorant.exe", "VALORANT").is_none());
        // False-positive regression guards:
        assert!(match_sensitive_window(&cfg, "chrome.exe", "4K Plus Gaming Monitor - YouTube").is_none());
        assert!(match_sensitive_window(&cfg, "msedge.exe", "Mobile Hotspot settings").is_none());
        assert!(match_sensitive_window(&cfg, "code.exe", "development.environment.ts").is_none());

        cfg.custom_keywords.push("my-secret-tab".into());
        assert!(match_sensitive_window(&cfg, "msedge.exe", "My-Secret-Tab - Edge").is_some());

        cfg.enabled = false;
        assert!(match_sensitive_window(&cfg, "Bitwarden.exe", "Password").is_none());
    }
}
