use base64::Engine;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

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
        use captcha::{generate, Difficulty};
        use rand::Rng;

        let captcha = generate(Difficulty::Easy);
        let code = captcha.chars_as_string().to_lowercase();
        let id: String = rand::thread_rng()
            .sample_iter(&rand::distributions::Alphanumeric)
            .take(16)
            .map(char::from)
            .collect();

        let mut codes = self.codes.lock().await;
        codes.insert(id.clone(), CaptchaEntry {
            code,
            expires_at: chrono::Utc::now() + chrono::Duration::minutes(5),
        });

        let png_data = captcha.as_png().unwrap_or_default();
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
        failures.remove(ip);
    }
}

pub type SharedCaptchaStore = Arc<CaptchaStore>;
