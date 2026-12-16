use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use super::config::AuthCodeSettings;

pub(super) fn unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Optional rolling local verification code bound to the gateway key.
///
/// The code rotates every `ttl_sec`; only the current window (plus an optional
/// configured grace window) is accepted. All MCP requests are rejected while
/// the code is missing, malformed, or expired.
#[derive(Clone)]
pub(super) struct AuthCodeVerifier {
    key_material: Vec<u8>,
    enabled: bool,
    ttl_sec: u64,
    grace_steps: u64,
    query_param: String,
    header_name: String,
}

impl AuthCodeVerifier {
    pub(super) fn new(key_material: &[u8], settings: &AuthCodeSettings) -> Self {
        Self {
            key_material: key_material.to_vec(),
            enabled: settings.enabled,
            ttl_sec: settings.ttl_sec.max(1),
            grace_steps: settings.grace_steps,
            query_param: settings.query_param.clone(),
            header_name: settings.header_name.clone(),
        }
    }

    pub(super) fn enabled(&self) -> bool {
        self.enabled
    }

    pub(super) fn ttl_sec(&self) -> u64 {
        self.ttl_sec
    }

    pub(super) fn query_param(&self) -> &str {
        &self.query_param
    }

    pub(super) fn header_name(&self) -> &str {
        &self.header_name
    }

    fn code_for_step(&self, step: u64) -> String {
        let mut hasher = Sha256::new();
        hasher.update(b"gemlatch-auth-code-v1\0");
        hasher.update(&self.key_material);
        hasher.update(b"\0");
        hasher.update(step.to_be_bytes());
        let digest = hasher.finalize();
        let value = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]) % 1_000_000;
        format!("{value:06}")
    }

    /// Current code and remaining seconds until it rolls over.
    pub(super) fn current(&self) -> (String, u64) {
        let now = unix_secs();
        let step = now / self.ttl_sec;
        let remaining = self.ttl_sec - (now % self.ttl_sec);
        (self.code_for_step(step), remaining)
    }

    pub(super) fn verify(&self, candidate: &str) -> bool {
        if !self.enabled {
            return true;
        }
        let candidate = candidate.trim();
        if candidate.len() != 6 || !candidate.bytes().all(|byte| byte.is_ascii_digit()) {
            return false;
        }
        let candidate_bytes = candidate.as_bytes();
        let step = unix_secs() / self.ttl_sec;
        let mut matched = false;
        for delta in 0..=self.grace_steps {
            if delta > step {
                break;
            }
            let expected = self.code_for_step(step - delta);
            let expected_bytes = expected.as_bytes();
            let mut diff = 0u8;
            for index in 0..candidate_bytes.len() {
                diff |= candidate_bytes[index] ^ expected_bytes[index];
            }
            if diff == 0 {
                matched = true;
            }
        }
        matched
    }
}
