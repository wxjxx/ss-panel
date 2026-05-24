use base64::Engine;
use captcha::{generate, Difficulty};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

pub struct CaptchaStore {
    codes: Mutex<HashMap<String, CaptchaEntry>>,
    failures: Mutex<HashMap<String, (u32, chrono::DateTime<chrono::Utc>)>>,
}

struct CaptchaEntry {
    code: String,
    expires_at: chrono::DateTime<chrono::Utc>,
}

impl CaptchaStore {
    pub fn new() -> Self {
        Self {
            codes: Mutex::new(HashMap::new()),
            failures: Mutex::new(HashMap::new()),
        }
    }

    pub async fn generate(&self) -> (String, String) {
        let (code, id, png_data) = {
            let captcha_image = generate(Difficulty::Easy);
            let code = captcha_image.chars_as_string().to_lowercase();
            let id = Uuid::new_v4().to_string();
            let png_data = captcha_image.as_png().unwrap_or_else(|| {
                tracing::warn!("Captcha PNG encoding returned None, using empty image");
                Vec::new()
            });
            (code, id, png_data)
        }; // captcha_image dropped here — not Send, can't hold across await

        let mut codes = self.codes.lock().await;
        codes.retain(|_, entry| chrono::Utc::now() <= entry.expires_at);

        codes.insert(id.clone(), CaptchaEntry {
            code,
            expires_at: chrono::Utc::now() + chrono::Duration::minutes(5),
        });

        let b64 = base64::engine::general_purpose::STANDARD.encode(&png_data);
        let image = format!("data:image/png;base64,{}", b64);

        (id, image)
    }

    pub async fn verify(&self, id: &str, code: &str) -> bool {
        let mut codes = self.codes.lock().await;
        if let Some(entry) = codes.remove(id) {
            if chrono::Utc::now() > entry.expires_at {
                return false;
            }
            return entry.code == code.to_lowercase();
        }
        false
    }

    pub async fn check_failure(&self, ip: &str) -> (u32, bool) {
        let threshold = 3;
        let cooldown = chrono::Duration::minutes(15);
        let mut failures = self.failures.lock().await;
        let now = chrono::Utc::now();
        let entry = failures.entry(ip.to_string()).or_insert((0, now));
        if now - entry.1 > cooldown {
            *entry = (1, now);
            return (1, false);
        }
        entry.0 += 1;
        entry.1 = now;
        (entry.0, entry.0 >= threshold)
    }

    pub async fn reset_failure(&self, ip: &str) {
        let mut failures = self.failures.lock().await;
        // Cleanup expired failure records
        let cooldown = chrono::Duration::minutes(15);
        let now = chrono::Utc::now();
        failures.retain(|_, (_, timestamp)| now - *timestamp <= cooldown);
        failures.remove(ip);
    }
}

pub type SharedCaptchaStore = Arc<CaptchaStore>;
