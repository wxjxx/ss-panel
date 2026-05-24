# Auth, Icons & Background System Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add username/password login with CAPTCHA + RBAC, auto-favicon fetching with icon library, and customizable background with glass/blur effect to SS Panel.

**Architecture:** JWT-based auth extended with role claims, admin middleware for protected routes. Login form on newtab gates access. Settings page rewritten as admin dashboard with sidebar navigation. Icons stored in IndexedDB with optional backend sync. Background settings in localStorage, rendered via CSS custom properties on newtab.

**Tech Stack:** Vue 3 + TypeScript + Pinia + Dexie.js (frontend), Rust + axum 0.8 + sqlx 0.8 + jsonwebtoken 9 + captcha crate (backend)

---

### File Map

**Create:**
- `server/migrations/002_add_role_and_disabled.sql`
- `server/src/auth/captcha.rs`
- `server/src/admin/mod.rs`
- `server/src/admin/handler.rs`
- `extension/src/ui/LoginForm.vue`
- `extension/src/ui/TopBar.vue`
- `extension/src/ui/Sidebar.vue`
- `extension/src/settings/UserManagement.vue`
- `extension/src/settings/IconLibrary.vue`
- `extension/src/settings/BackgroundSettings.vue`

**Modify:**
- `server/Cargo.toml`
- `server/src/main.rs`
- `server/src/auth/mod.rs`
- `server/src/auth/handler.rs`
- `server/src/auth/middleware.rs`
- `extension/src/core/types.ts`
- `extension/src/core/store.ts`
- `extension/src/core/datasource/remote.ts`
- `extension/src/core/datasource/local.ts`
- `extension/src/newtab/App.vue`
- `extension/src/settings/App.vue`
- `extension/src/ui/EditDialog.vue`

---

### Task 1: DB Migration — Add role and disabled to users

**Files:**
- Create: `server/migrations/002_add_role_and_disabled.sql`

- [ ] **Step 1: Create migration file**

```sql
ALTER TABLE users ADD COLUMN IF NOT EXISTS role TEXT NOT NULL DEFAULT 'user';
ALTER TABLE users ADD COLUMN IF NOT EXISTS disabled BOOLEAN NOT NULL DEFAULT FALSE;

CREATE INDEX IF NOT EXISTS idx_users_role ON users(role);
```

- [ ] **Step 2: Run migration to verify**

Run: `cd server && sqlx migrate run`
Expected: Migration applied successfully (or "no migrations pending" if already applied)

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/migrations/002_add_role_and_disabled.sql && git commit -m "feat: add role and disabled columns to users table"
```

---

### Task 2: Add captcha crate dependency

**Files:**
- Modify: `server/Cargo.toml`

- [ ] **Step 1: Add captcha crate**

Add to `[dependencies]` in `server/Cargo.toml`:
```toml
captcha = "0.9"
```

- [ ] **Step 2: Build to verify dependency resolves**

Run: `cd server && cargo build 2>&1 | head -20`
Expected: Compiles without error

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/Cargo.toml server/Cargo.lock && git commit -m "feat: add captcha crate dependency"
```

---

### Task 3: Update JWT to include role

**Files:**
- Modify: `server/src/auth/middleware.rs`
- Modify: `server/src/auth/mod.rs`

- [ ] **Step 1: Update Claims struct and create_token in middleware.rs**

Read the current `server/src/auth/middleware.rs`. Replace the `Claims` struct and `create_token` function:

```rust
// Replace Claims struct:
#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub exp: usize,
}

// Replace create_token function signature and body:
pub fn create_token(user_id: String, role: String, secret: &str) -> Result<String, AppError> {
    let exp = (Utc::now() + Duration::days(7)).timestamp() as usize;
    let claims = Claims {
        sub: user_id,
        role,
        exp,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::Auth("Failed to create token".into()))
}
```

- [ ] **Step 2: Update auth_middleware to extract and include role**

In `auth_middleware`, after parsing `user_id`, extract role and include it in `AuthUser`:

```rust
// After user_id parse, extract role:
let claims = &token_data.claims;

// Update AuthUser insert:
req.extensions_mut().insert(AuthUser {
    user_id,
    role: claims.role.clone(),
});
```

- [ ] **Step 3: Update AuthUser struct**

```rust
#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub role: String,
}
```

- [ ] **Step 4: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -5`
Expected: Compiles without error (call site errors expected — will fix in next tasks)

- [ ] **Step 5: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/src/auth/middleware.rs && git commit -m "feat: add role to JWT claims and AuthUser"
```

---

### Task 4: Add CAPTCHA module

**Files:**
- Create: `server/src/auth/captcha.rs`
- Modify: `server/src/auth/mod.rs`

- [ ] **Step 1: Create captcha.rs**

```rust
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
        use captcha::{gen, Difficulty};
        use rand::Rng;

        let captcha = gen(Difficulty::Easy);
        let code = captcha.chars_as_string().to_lowercase();
        let id: String = rand::thread_rng()
            .sample_iter(&rand::distr::Alphanumeric)
            .take(16)
            .map(char::from)
            .collect();

        let mut codes = self.codes.lock().await;
        codes.insert(id.clone(), CaptchaEntry {
            code,
            expires_at: chrono::Utc::now() + chrono::Duration::minutes(5),
        });

        // Encode captcha image as base64 PNG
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
```

- [ ] **Step 2: Update auth/mod.rs to declare captcha module and add to AuthRequest**

Add module declaration:
```rust
pub mod captcha;
pub mod handler;
pub mod middleware;
```

Add captcha fields to `AuthRequest`:
```rust
#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub captcha_id: Option<String>,
    #[serde(default)]
    pub captcha_code: Option<String>,
}
```

Add role to `AuthResponse`:
```rust
#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub role: String,
}
```

- [ ] **Step 3: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -10`
Expected: Compiles (may have unused warnings — will resolve in next tasks)

- [ ] **Step 4: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/src/auth/captcha.rs server/src/auth/mod.rs && git commit -m "feat: add CAPTCHA generation and verification module"
```

---

### Task 5: Add Cargo dependencies for captcha.rs

**Files:**
- Modify: `server/Cargo.toml`

- [ ] **Step 1: Add required crates**

Add to `[dependencies]`:
```toml
rand = "0.8"
base64 = "0.22"
```

- [ ] **Step 2: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -5`
Expected: Compiles without error

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/Cargo.toml server/Cargo.lock && git commit -m "chore: add rand and base64 dependencies for captcha"
```

---

### Task 6: Update login handler for CAPTCHA and role

**Files:**
- Modify: `server/src/auth/handler.rs`

- [ ] **Step 1: Rewrite handler.rs — remove register, add login with captcha + role**

```rust
use axum::{Json, extract::State, Extension};
use bcrypt::verify;
use sqlx::PgPool;

use crate::error::AppError;
use super::middleware::JwtSecret;
use super::captcha::SharedCaptchaStore;
use super::{AuthRequest, AuthResponse};

pub async fn login(
    State(pool): State<PgPool>,
    Extension(jwt_secret): Extension<JwtSecret>,
    Extension(captcha_store): Extension<SharedCaptchaStore>,
    axum::extract::ConnectInfo(addr): axum::extract::ConnectInfo<std::net::SocketAddr>,
    Json(req): Json<AuthRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    if req.username.trim().is_empty() || req.password.is_empty() {
        return Err(AppError::Auth("用户名或密码错误".into()));
    }

    let ip = addr.ip().to_string();

    // Check if CAPTCHA is required
    let (fails, need_captcha) = captcha_store.check_failure(&ip).await;
    if need_captcha {
        match (req.captcha_id.as_deref(), req.captcha_code.as_deref()) {
            (Some(id), Some(code)) => {
                if !captcha_store.verify(id, code).await {
                    return Err(AppError::Validation("验证码错误".into()));
                }
            }
            _ => {
                return Err(AppError::Validation("需要验证码".into()));
            }
        }
    }

    let (user_id, password_hash, role, disabled): (uuid::Uuid, String, String, bool) =
        sqlx::query_as(
            "SELECT id, password, role, disabled FROM users WHERE username = $1"
        )
        .bind(&req.username)
        .fetch_optional(&pool)
        .await?
        .ok_or_else(|| AppError::Auth("用户名或密码错误".into()))?;

    if disabled {
        return Err(AppError::Auth("账号已被禁用".into()));
    }

    let valid = verify(&req.password, &password_hash)
        .map_err(|_| AppError::Auth("用户名或密码错误".into()))?;

    if !valid {
        return Err(AppError::Auth("用户名或密码错误".into()));
    }

    captcha_store.reset_failure(&ip).await;

    let token = super::middleware::create_token(
        user_id.to_string(),
        role.clone(),
        &jwt_secret.0,
    )?;

    Ok(Json(AuthResponse { token, role }))
}
```

- [ ] **Step 2: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -5`
Expected: Compiles without error

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/src/auth/handler.rs && git commit -m "feat: update login with CAPTCHA verification and role support"
```

---

### Task 7: Add GET /api/auth/me endpoint

**Files:**
- Modify: `server/src/auth/handler.rs`

- [ ] **Step 1: Add me() function at end of handler.rs**

```rust
use serde::Serialize;

#[derive(Serialize)]
pub struct MeResponse {
    pub username: String,
    pub role: String,
}

pub async fn me(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<super::middleware::AuthUser>,
) -> Result<Json<MeResponse>, AppError> {
    let (username, role): (String, String) = sqlx::query_as(
        "SELECT username, role FROM users WHERE id = $1"
    )
    .bind(auth_user.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    Ok(Json(MeResponse { username, role }))
}
```

- [ ] **Step 2: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -5`
Expected: Compiles without error

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/src/auth/handler.rs && git commit -m "feat: add GET /api/auth/me endpoint"
```

---

### Task 8: Add PUT /api/auth/password endpoint

**Files:**
- Modify: `server/src/auth/handler.rs`

- [ ] **Step 1: Add change_password() function at end of handler.rs**

```rust
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ChangePasswordRequest {
    pub old_password: String,
    pub new_password: String,
}

pub async fn change_password(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<super::middleware::AuthUser>,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<axum::http::StatusCode, AppError> {
    if req.new_password.len() < 6 {
        return Err(AppError::Validation("密码至少6位".into()));
    }

    let current_hash: (String,) = sqlx::query_as(
        "SELECT password FROM users WHERE id = $1"
    )
    .bind(auth_user.user_id)
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    let valid = verify(&req.old_password, &current_hash.0)
        .unwrap_or(false);

    if !valid {
        return Err(AppError::Auth("原密码错误".into()));
    }

    let new_hash = bcrypt::hash(&req.new_password, bcrypt::DEFAULT_COST)
        .map_err(|_| AppError::Auth("Failed to hash password".into()))?;

    sqlx::query("UPDATE users SET password = $1 WHERE id = $2")
        .bind(&new_hash)
        .bind(auth_user.user_id)
        .execute(&pool)
        .await?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}
```

- [ ] **Step 2: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -5`
Expected: Compiles without error

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/src/auth/handler.rs && git commit -m "feat: add PUT /api/auth/password endpoint"
```

---

### Task 9: Create admin module with middleware and handlers

**Files:**
- Create: `server/src/admin/mod.rs`
- Create: `server/src/admin/handler.rs`

- [ ] **Step 1: Create admin/mod.rs**

```rust
pub mod handler;
```

- [ ] **Step 2: Create admin/handler.rs with full CRUD**

```rust
use axum::{Json, extract::{State, Path}, Extension};
use sqlx::PgPool;
use uuid::Uuid;
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::auth::middleware::AuthUser;

// Ensure caller is admin
fn check_admin(user: &AuthUser) -> Result<(), AppError> {
    if user.role != "admin" {
        return Err(AppError::Auth("Admin access required".into()));
    }
    Ok(())
}

#[derive(Serialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub username: String,
    pub role: String,
    pub disabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub password: String,
    #[serde(default = "default_role")]
    pub role: String,
}

fn default_role() -> String { "user".into() }

#[derive(Deserialize)]
pub struct UpdateUserRequest {
    pub username: Option<String>,
    pub password: Option<String>,
    pub role: Option<String>,
    pub disabled: Option<bool>,
}

// List users
pub async fn list_users(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
) -> Result<Json<Vec<UserInfo>>, AppError> {
    check_admin(&auth_user)?;

    let users = sqlx::query_as!(
        UserInfo,
        "SELECT id, username, role, disabled, created_at FROM users ORDER BY created_at DESC"
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(users))
}

// Create user
pub async fn create_user(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Json(req): Json<CreateUserRequest>,
) -> Result<Json<UserInfo>, AppError> {
    check_admin(&auth_user)?;

    if req.username.trim().is_empty() || req.password.len() < 6 {
        return Err(AppError::Validation("用户名不能为空，密码至少6位".into()));
    }

    let password_hash = bcrypt::hash(&req.password, bcrypt::DEFAULT_COST)
        .map_err(|_| AppError::Auth("Failed to hash password".into()))?;

    let user = sqlx::query_as!(
        UserInfo,
        "INSERT INTO users (id, username, password, role) VALUES ($1, $2, $3, $4) RETURNING id, username, role, disabled, created_at",
        Uuid::new_v4(),
        req.username.trim(),
        password_hash,
        req.role,
    )
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        if let sqlx::Error::Database(ref dbe) = e {
            if dbe.constraint() == Some("users_username_key") {
                return AppError::Validation("用户名已存在".into());
            }
        }
        AppError::Database(e)
    })?;

    Ok(Json(user))
}

// Update user
pub async fn update_user(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Path(user_id): Path<Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<UserInfo>, AppError> {
    check_admin(&auth_user)?;

    // Cannot modify self
    if user_id == auth_user.user_id {
        return Err(AppError::Validation("不能修改自己的账号".into()));
    }

    // Build dynamic update
    if let Some(username) = req.username.as_deref() {
        sqlx::query("UPDATE users SET username = $1 WHERE id = $2")
            .bind(username.trim())
            .bind(user_id)
            .execute(&pool)
            .await
            .map_err(|e| {
                if let sqlx::Error::Database(ref dbe) = e {
                    if dbe.constraint() == Some("users_username_key") {
                        return AppError::Validation("用户名已存在".into());
                    }
                }
                AppError::Database(e)
            })?;
    }
    if let Some(password) = req.password.as_deref() {
        if password.len() >= 6 {
            let hash = bcrypt::hash(password, bcrypt::DEFAULT_COST)
                .map_err(|_| AppError::Auth("Failed to hash".into()))?;
            sqlx::query("UPDATE users SET password = $1 WHERE id = $2")
                .bind(&hash).bind(user_id).execute(&pool).await?;
        }
    }
    if let Some(ref role) = req.role {
        sqlx::query("UPDATE users SET role = $1 WHERE id = $2")
            .bind(role).bind(user_id).execute(&pool).await?;
    }
    if let Some(disabled) = req.disabled {
        sqlx::query("UPDATE users SET disabled = $1 WHERE id = $2")
            .bind(disabled).bind(user_id).execute(&pool).await?;
    }

    let user = sqlx::query_as!(
        UserInfo,
        "SELECT id, username, role, disabled, created_at FROM users WHERE id = $1",
        user_id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    Ok(Json(user))
}

// Delete user
pub async fn delete_user(
    State(pool): State<PgPool>,
    Extension(auth_user): Extension<AuthUser>,
    Path(user_id): Path<Uuid>,
) -> Result<axum::http::StatusCode, AppError> {
    check_admin(&auth_user)?;

    if user_id == auth_user.user_id {
        return Err(AppError::Validation("不能删除自己的账号".into()));
    }

    let rows = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&pool)
        .await?
        .rows_affected();

    if rows == 0 {
        return Err(AppError::NotFound("User not found".into()));
    }

    Ok(axum::http::StatusCode::NO_CONTENT)
}
```

- [ ] **Step 3: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -10`
Expected: Compiles without error

- [ ] **Step 4: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/src/admin/ && git commit -m "feat: add admin user CRUD handlers"
```

---

### Task 10: Update main.rs — routes, admin seed, captcha store

**Files:**
- Modify: `server/src/main.rs`

- [ ] **Step 1: Update main.rs**

Read current `server/src/main.rs`. Rewrite with all new routes and state:

```rust
mod auth;
mod admin;
mod config;
mod db;
mod error;
mod import;
mod nav;

use axum::middleware as axum_middleware;
use axum::Extension;
use std::sync::Arc;
use auth::captcha::CaptchaStore;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = config::Config::from_env().unwrap_or_else(|e| {
        tracing::error!("Failed to load config: {}", e);
        std::process::exit(1);
    });

    let pool = db::connect(&config.database_url).await.unwrap_or_else(|e| {
        tracing::error!("Failed to connect to database: {}", e);
        std::process::exit(1);
    });

    sqlx::migrate!().run(&pool).await.unwrap_or_else(|e| {
        tracing::error!("Failed to run migrations: {}", e);
        std::process::exit(1);
    });

    // Seed first admin if no users exist
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap_or((0,));
    if count.0 == 0 {
        let hash = bcrypt::hash("admin123", bcrypt::DEFAULT_COST)
            .expect("Failed to hash default password");
        sqlx::query("INSERT INTO users (id, username, password, role) VALUES (gen_random_uuid(), 'admin', $1, 'admin')")
            .bind(&hash)
            .execute(&pool)
            .await
            .unwrap_or_else(|e| {
                tracing::error!("Failed to create default admin: {}", e);
                std::process::exit(1);
            });
        tracing::warn!("No users found, created default admin (admin/admin123)");
    }

    let jwt_secret = auth::middleware::JwtSecret(config.jwt_secret.clone());
    let captcha_store: Arc<CaptchaStore> = Arc::new(CaptchaStore::new());

    let captcha_route = axum::Router::new()
        .route("/api/auth/captcha", axum::routing::get(get_captcha));

    let public_routes = axum::Router::new()
        .route("/health", axum::routing::get(|| async { "OK" }))
        .route("/api/auth/login", axum::routing::post(auth::handler::login));

    let user_routes = axum::Router::new()
        .route("/api/auth/me", axum::routing::get(auth::handler::me))
        .route("/api/auth/password", axum::routing::put(auth::handler::change_password))
        .route("/api/items", axum::routing::get(nav::handler::list_items).post(nav::handler::create_item))
        .route("/api/items/reorder", axum::routing::patch(nav::handler::reorder_items))
        .route("/api/items/{id}", axum::routing::put(nav::handler::update_item).delete(nav::handler::delete_item))
        .route("/api/categories", axum::routing::get(nav::handler::list_categories).post(nav::handler::create_category))
        .route("/api/categories/{id}", axum::routing::put(nav::handler::update_category).delete(nav::handler::delete_category))
        .route("/api/export", axum::routing::get(import::handler::export_all))
        .route("/api/import", axum::routing::post(import::handler::import_all))
        .layer(axum_middleware::from_fn(auth::middleware::auth_middleware));

    let admin_routes = axum::Router::new()
        .route("/api/admin/users", axum::routing::get(admin::handler::list_users).post(admin::handler::create_user))
        .route("/api/admin/users/{id}", axum::routing::put(admin::handler::update_user).delete(admin::handler::delete_user))
        .layer(axum_middleware::from_fn(auth::middleware::auth_middleware));

    let app = axum::Router::new()
        .merge(captcha_route)
        .merge(public_routes)
        .merge(user_routes)
        .merge(admin_routes)
        .with_state(pool.clone())
        .layer(Extension(jwt_secret))
        .layer(Extension(captcha_store.clone()));

    let addr = format!("{}:{}", config.host, config.port);
    tracing::info!("Server starting on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap_or_else(|e| {
        tracing::error!("Failed to bind address {}: {}", addr, e);
        std::process::exit(1);
    });

    axum::serve(listener, app).await.unwrap_or_else(|e| {
        tracing::error!("Server error: {}", e);
        std::process::exit(1);
    });
}

async fn get_captcha(
    Extension(store): Extension<Arc<CaptchaStore>>,
) -> axum::Json<serde_json::Value> {
    let (id, image) = store.generate().await;
    axum::Json(serde_json::json!({
        "captcha_id": id,
        "image": image,
    }))
}
```

- [ ] **Step 2: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -10`
Expected: Compiles without error

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add server/src/main.rs && git commit -m "feat: wire up auth, captcha, admin routes and admin seed"
```

---

### Task 11: Ensure tower-http features for ConnectInfo

**Files:**
- Modify: `server/Cargo.toml`

- [ ] **Step 1: Verify tower-http has required features**

Check `server/Cargo.toml` — if tower-http uses `features = ["cors"]`, no change needed. The `ConnectInfo` extractor works via `into_make_service_with_connect_info` which is already handled in Task 10's serve call.

- [ ] **Step 2: Build to verify**

Run: `cd server && cargo build 2>&1 | tail -5`
Expected: Compiles without error

- [ ] **Step 3: No commit needed (already covered by Task 10)**

---

### Task 12: Update frontend types

**Files:**
- Modify: `extension/src/core/types.ts`

- [ ] **Step 1: Add new types to types.ts**

```typescript
// Auth types
export interface AuthState {
  token: string | null;
  username: string | null;
  role: string | null;
}

export interface LoginResponse {
  token: string;
  role: string;
}

export interface MeResponse {
  username: string;
  role: string;
}

export interface CaptchaData {
  captcha_id: string;
  image: string;
}

export interface UserInfo {
  id: string;
  username: string;
  role: string;
  disabled: boolean;
  createdAt: string;
}

// Icon types
export interface IconEntry {
  id: string;
  dataUrl: string;
  sourceUrl?: string;
  domain?: string;
  isCustom: boolean;
  createdAt: string;
}

// Background types
export type BackgroundType = 'none' | 'preset' | 'custom';

export interface BackgroundSettings {
  type: BackgroundType;
  presetId?: string;
  customDataUrl?: string;
  glassEffect: boolean;
  opacity: number;
}

export const PRESET_BACKGROUNDS: { id: string; name: string; css: string }[] = [
  { id: 'gradient-ocean', name: '海洋', css: 'linear-gradient(135deg, #0ea5e9 0%, #0891b2 50%, #0c4a6e 100%)' },
  { id: 'gradient-sunset', name: '日落', css: 'linear-gradient(135deg, #f97316 0%, #e11d48 50%, #701a75 100%)' },
  { id: 'gradient-forest', name: '森林', css: 'linear-gradient(135deg, #22c55e 0%, #166534 50%, #14532d 100%)' },
  { id: 'gradient-midnight', name: '午夜', css: 'linear-gradient(135deg, #6366f1 0%, #4338ca 50%, #1e1b4b 100%)' },
  { id: 'gradient-rose', name: '玫瑰', css: 'linear-gradient(135deg, #f43f5e 0%, #e11d48 50%, #be185d 100%)' },
  { id: 'gradient-neutral', name: '素灰', css: 'linear-gradient(135deg, #9ca3af 0%, #6b7280 50%, #374151 100%)' },
];
```

- [ ] **Step 2: Verify type-check**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | head -10`
Expected: No new errors (may have existing unrelated warnings)

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/core/types.ts && git commit -m "feat: add auth, icon, and background types"
```

---

### Task 13: Update store with auth module

**Files:**
- Modify: `extension/src/core/store.ts`

- [ ] **Step 1: Add auth state and actions to store.ts**

Add after existing `loadSettings`/`saveSettings`:

```typescript
const AUTH_KEY = 'ss-panel-auth';

function loadAuth(): AuthState {
  const raw = localStorage.getItem(AUTH_KEY);
  if (raw) {
    try { return JSON.parse(raw); } catch { /* ignore */ }
  }
  return { token: null, username: null, role: null };
}

function saveAuth(a: AuthState) {
  localStorage.setItem(AUTH_KEY, JSON.stringify(a));
}
```

Add inside `useStore` after the existing state declarations:

```typescript
// --- Auth ---
const auth = ref<AuthState>(loadAuth());
const isLoggedIn = computed(() => !!auth.value.token);
const isAdmin = computed(() => auth.value.role === 'admin');
```

Add auth actions inside `useStore`:

```typescript
async function fetchCaptcha(): Promise<CaptchaData> {
  const res = await fetch(`${settings.value.backendUrl}/api/auth/captcha`);
  if (!res.ok) throw new Error('Failed to fetch captcha');
  return res.json();
}

async function login(username: string, password: string, captchaId?: string, captchaCode?: string): Promise<void> {
  const body: Record<string, string> = { username, password };
  if (captchaId && captchaCode) {
    body.captcha_id = captchaId;
    body.captcha_code = captchaCode;
  }
  const res = await fetch(`${settings.value.backendUrl}/api/auth/login`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });
  if (!res.ok) {
    const err = await res.json().catch(() => ({}));
    throw new Error(err.error || 'Login failed');
  }
  const data: LoginResponse = await res.json();
  auth.value = { token: data.token, username, role: data.role };
  saveAuth(auth.value);
}

async function fetchMe(): Promise<void> {
  if (!auth.value.token) return;
  try {
    const res = await fetch(`${settings.value.backendUrl}/api/auth/me`, {
      headers: { 'Authorization': `Bearer ${auth.value.token}` },
    });
    if (res.ok) {
      const me: MeResponse = await res.json();
      auth.value.username = me.username;
      auth.value.role = me.role;
      saveAuth(auth.value);
    }
  } catch { /* offline or server unreachable */ }
}

function logout() {
  auth.value = { token: null, username: null, role: null };
  saveAuth(auth.value);
  settings.value.dataSource = 'local';
  saveSettings(settings.value);
  ds = initDataSource();
}
```

Update `initDataSource` to use auth token:

```typescript
function initDataSource(): DataSource {
  if (settings.value.dataSource === 'remote' && settings.value.backendUrl && auth.value.token) {
    return new RemoteDataSource(settings.value.backendUrl, () => auth.value.token!);
  }
  return new LocalDataSource();
}
```

Update the return statement to include new auth exports:

```typescript
return {
  items, categories, searchQuery, settings, capabilities, syncStatus,
  // Auth
  auth, isLoggedIn, isAdmin,
  filteredItems, itemsByCategory,
  loadData, addItem, editItem, removeItem, reorder,
  addCategory, editCategory, removeCategory,
  updateSettings, exportData, importData,
  // Auth actions
  login, logout, fetchMe, fetchCaptcha,
};
```

- [ ] **Step 2: Verify type-check**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | head -15`
Expected: No new errors from store.ts

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/core/store.ts && git commit -m "feat: add auth module to store with login/logout/captcha"
```

---

### Task 14: Create LoginForm component

**Files:**
- Create: `extension/src/ui/LoginForm.vue`

- [ ] **Step 1: Create LoginForm.vue**

```vue
<template>
  <div class="login-overlay">
    <div class="login-card">
      <div class="login-logo">SS Panel</div>
      <div class="login-subtitle">个人导航面板</div>

      <div class="login-field">
        <label>用户名</label>
        <input v-model="username" placeholder="请输入用户名" @keyup.enter="onLogin" />
      </div>
      <div class="login-field">
        <label>密码</label>
        <input v-model="password" type="password" placeholder="请输入密码" @keyup.enter="onLogin" />
      </div>

      <div v-if="needCaptcha" class="login-field">
        <label>验证码</label>
        <div class="captcha-row">
          <input v-model="captchaCode" placeholder="请输入验证码" @keyup.enter="onLogin" />
          <img v-if="captchaImage" :src="captchaImage" class="captcha-img" @click="refreshCaptcha" title="点击刷新" />
        </div>
      </div>

      <div v-if="errorMsg" class="login-error">{{ errorMsg }}</div>

      <button class="login-btn" @click="onLogin" :disabled="loading">
        {{ loading ? '登录中...' : '登 录' }}
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useStore } from '@/core/store';

const store = useStore();

const username = ref('');
const password = ref('');
const captchaCode = ref('');
const captchaImage = ref('');
const captchaId = ref('');
const needCaptcha = ref(false);
const errorMsg = ref('');
const loading = ref(false);

async function refreshCaptcha() {
  try {
    const data = await store.fetchCaptcha();
    captchaId.value = data.captcha_id;
    captchaImage.value = data.image;
  } catch {
    // Server may be down
  }
}

async function onLogin() {
  if (!username.value || !password.value) {
    errorMsg.value = '请输入用户名和密码';
    return;
  }
  loading.value = true;
  errorMsg.value = '';
  try {
    await store.login(
      username.value,
      password.value,
      needCaptcha.value ? captchaId.value : undefined,
      needCaptcha.value ? captchaCode.value : undefined,
    );
  } catch (e: any) {
    const msg = e.message || '登录失败';
    errorMsg.value = msg;
    if (msg.includes('验证码')) {
      needCaptcha.value = true;
      await refreshCaptcha();
    }
    loading.value = false;
  }
}
</script>

<style scoped>
.login-overlay {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 100vh;
  background: #f0f2f5;
}
.login-card {
  background: white;
  border-radius: 16px;
  padding: 36px 32px;
  width: 380px;
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.08);
}
.login-logo {
  text-align: center;
  font-size: 28px;
  font-weight: 700;
  color: #1a73e8;
}
.login-subtitle {
  text-align: center;
  font-size: 13px;
  color: #999;
  margin-bottom: 24px;
}
.login-field {
  margin-bottom: 14px;
}
.login-field label {
  display: block;
  font-size: 13px;
  color: #666;
  margin-bottom: 4px;
}
.login-field input {
  width: 100%;
  padding: 10px 12px;
  border: 1px solid #ddd;
  border-radius: 10px;
  font-size: 14px;
  box-sizing: border-box;
  outline: none;
}
.login-field input:focus {
  border-color: #1a73e8;
}
.captcha-row {
  display: flex;
  gap: 10px;
  align-items: center;
}
.captcha-row input {
  flex: 1;
}
.captcha-img {
  width: 100px;
  height: 40px;
  border-radius: 8px;
  cursor: pointer;
  border: 1px solid #ddd;
}
.login-error {
  font-size: 13px;
  color: #e74c3c;
  margin-bottom: 12px;
  text-align: center;
}
.login-btn {
  width: 100%;
  padding: 12px;
  border: none;
  border-radius: 10px;
  background: #1a73e8;
  color: white;
  font-size: 15px;
  cursor: pointer;
}
.login-btn:hover { background: #1557b0; }
.login-btn:disabled { opacity: 0.6; cursor: not-allowed; }
</style>
```

- [ ] **Step 2: Verify build**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | head -10 && npx vite build 2>&1 | tail -10`
Expected: Builds without errors

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/ui/LoginForm.vue && git commit -m "feat: add LoginForm component with CAPTCHA support"
```

---

### Task 15: Update newtab/App.vue with auth gate

**Files:**
- Modify: `extension/src/newtab/App.vue`

- [ ] **Step 1: Read current App.vue, then rewrite with auth gate**

Read `extension/src/newtab/App.vue` first. Then replace its template to add login gating:

**Template changes** (replace existing template):
```vue
<template>
  <div class="app" :style="backgroundStyle">
    <!-- Not logged in: show login -->
    <LoginForm v-if="!store.isLoggedIn" />

    <!-- Logged in: show dashboard -->
    <template v-else>
      <header class="top-bar">
        <SearchBar v-model="store.searchQuery" />
        <div class="top-actions">
          <button class="icon-btn" title="设置" @click="openSettings">⚙️</button>
          <div class="user-avatar" :title="store.auth.username">{{ firstChar }}</div>
        </div>
      </header>

      <!-- Rest of existing template (empty state, categories, etc.) stays the same -->
      <template v-if="store.categories.length === 0 && store.items.length === 0">
        <div class="empty-state">
          <p>暂无书签。</p>
          <p>点击下方按钮添加第一个书签。</p>
          <button class="btn-primary" @click="openAddDialog()">添加书签</button>
        </div>
      </template>

      <template v-else>
        <CategorySection
          v-if="uncategorizedItems.length"
          name="未分类"
          :items="uncategorizedItems"
          @add="openAddDialog()"
          @edit="openEditDialog"
          @delete="onDeleteItem"
        />

        <CategorySection
          v-for="cat in store.categories"
          :key="cat.id"
          :name="cat.name"
          :items="store.itemsByCategory.get(cat.id) ?? []"
          @add="openAddDialog(cat.id)"
          @edit="openEditDialog"
          @delete="onDeleteItem"
        />
      </template>

      <EditDialog
        :visible="dialogVisible"
        :item="editingItem"
        :category-id="newItemCategoryId"
        :categories="store.categories"
        @save="onSaveItem"
        @close="dialogVisible = false"
      />
    </template>
  </div>
</template>
```

**Script changes** — add imports and computed:

```typescript
import LoginForm from '@/ui/LoginForm.vue';
// Add to existing imports

// Add after existing computed declarations:
const firstChar = computed(() => store.auth.username?.charAt(0).toUpperCase() ?? '?');

// Add background style computed:
const backgroundSettings = computed(() => {
  const saved = localStorage.getItem('ss-panel-background');
  if (saved) {
    try { return JSON.parse(saved); } catch { /* ignore */ }
  }
  return { type: 'none', glassEffect: false, opacity: 1.0 };
});

const backgroundStyle = computed(() => {
  const bg = backgroundSettings.value;
  if (bg.type === 'none') return {};
  let image: string;
  if (bg.type === 'preset' && bg.presetId) {
    const preset = PRESET_BACKGROUNDS.find((p: any) => p.id === bg.presetId);
    image = preset?.css ?? '';
  } else if (bg.type === 'custom' && bg.customDataUrl) {
    image = `url(${bg.customDataUrl}) center / cover no-repeat`;
  } else {
    return {};
  }
  return {
    background: image,
    backgroundSize: 'cover',
    backgroundPosition: 'center',
    backgroundAttachment: 'fixed',
  };
});
```

**Style changes** — add to `<style>` block:

```css
.user-avatar {
  width: 36px; height: 36px;
  border-radius: 50%;
  background: #1a73e8; color: white;
  display: flex; align-items: center; justify-content: center;
  font-size: 14px; font-weight: 600; cursor: pointer;
}
```

- [ ] **Step 2: Verify build**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | head -15`
Expected: No new errors

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/newtab/App.vue && git commit -m "feat: add auth gate and user avatar to newtab"
```

---

### Task 16: Create Sidebar component

**Files:**
- Create: `extension/src/ui/Sidebar.vue`

- [ ] **Step 1: Create Sidebar.vue**

```vue
<template>
  <aside class="sidebar" :class="{ collapsed }">
    <div class="sidebar-toggle" @click="collapsed = !collapsed">
      {{ collapsed ? '▶' : '◀' }}
    </div>

    <div v-if="!collapsed" class="sidebar-menu">
      <div class="menu-group-label">导航</div>
      <div
        v-for="item in navItems"
        :key="item.key"
        class="menu-item"
        :class="{ active: activeKey === item.key }"
        @click="$emit('select', item.key)"
      >
        <span class="menu-icon">{{ item.icon }}</span>
        <span>{{ item.label }}</span>
      </div>

      <div v-if="isAdmin" class="menu-group-label">系统</div>
      <div
        v-if="isAdmin"
        class="menu-item"
        :class="{ active: activeKey === 'users' }"
        @click="$emit('select', 'users')"
      >
        <span class="menu-icon">👥</span>
        <span>用户管理</span>
      </div>

      <div class="menu-group-label">账户</div>
      <div class="menu-item logout-item" @click="onLogout">
        <span class="menu-icon">🚪</span>
        <span>退出登录</span>
      </div>
    </div>

    <div v-else class="sidebar-icons">
      <span v-for="item in navItems" :key="item.key"
        :title="item.label" class="sidebar-icon"
        :class="{ active: activeKey === item.key }"
        @click="$emit('select', item.key)">{{ item.icon }}</span>
      <span v-if="isAdmin" title="用户管理" class="sidebar-icon"
        :class="{ active: activeKey === 'users' }"
        @click="$emit('select', 'users')">👥</span>
      <span title="退出登录" class="sidebar-icon" @click="onLogout">🚪</span>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useStore } from '@/core/store';

defineProps<{
  activeKey: string;
}>();

const emit = defineEmits<{
  select: [key: string];
}>();

const store = useStore();
const collapsed = ref(false);
const isAdmin = computed(() => store.isAdmin);

const navItems = [
  { key: 'categories', icon: '📂', label: '分类管理' },
  { key: 'icons', icon: '🖼️', label: '图标库' },
  { key: 'background', icon: '🎨', label: '背景设置' },
  { key: 'data', icon: '📤', label: '数据管理' },
];

function onLogout() {
  store.logout();
}
</script>

<script lang="ts">
import { computed } from 'vue';
</script>

<style scoped>
.sidebar {
  width: 200px;
  background: white;
  border-right: 1px solid #eee;
  padding: 16px 0;
  flex-shrink: 0;
  position: relative;
  transition: width 0.2s;
}
.sidebar.collapsed {
  width: 56px;
}
.sidebar-toggle {
  position: absolute;
  top: 8px;
  right: 8px;
  font-size: 12px;
  cursor: pointer;
  color: #999;
  padding: 4px;
}
.menu-group-label {
  padding: 12px 20px 4px;
  font-size: 11px;
  color: #999;
  text-transform: uppercase;
  letter-spacing: 0.5px;
}
.menu-item {
  padding: 10px 20px;
  font-size: 14px;
  color: #555;
  cursor: pointer;
  display: flex;
  align-items: center;
  gap: 8px;
}
.menu-item:hover { background: #f5f5f5; }
.menu-item.active {
  color: #1a73e8;
  background: #e8f0fe;
  font-weight: 500;
}
.menu-icon { font-size: 16px; }
.logout-item { color: #e74c3c; }
.sidebar-icons {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  padding-top: 24px;
}
.sidebar-icon {
  font-size: 18px;
  cursor: pointer;
  opacity: 0.5;
}
.sidebar-icon.active { opacity: 1; }
</style>
```

- [ ] **Step 2: Fix the misplaced computed import** — The `computed` import belongs in the main `<script setup>` block. Move it there:

In the `<script setup lang="ts">` block, add:
```typescript
import { ref, computed } from 'vue';
```

And remove the second `<script lang="ts">` block entirely.

- [ ] **Step 3: Verify build**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | head -10`
Expected: No new errors

- [ ] **Step 4: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/ui/Sidebar.vue && git commit -m "feat: add Sidebar component for settings page"
```

---

### Task 17: Rewrite settings/App.vue with sidebar layout

**Files:**
- Modify: `extension/src/settings/App.vue`

- [ ] **Step 1: Read current settings/App.vue, then rewrite**

Read `extension/src/settings/App.vue` first. Rewrite with sidebar layout:

```vue
<template>
  <div class="settings-shell">
    <header class="settings-topbar">
      <span class="settings-logo">SS Panel</span>
      <span class="settings-badge">管理后台</span>
      <div class="settings-topbar-right">
        <span class="connection-dot" :class="store.syncStatus"></span>
        <span class="connection-text">{{ store.auth.username || '离线' }}</span>
      </div>
    </header>

    <div class="settings-body">
      <Sidebar :activeKey="section" @select="section = $event" />

      <main class="settings-content">
        <div class="breadcrumb">设置 / {{ sectionTitle }}</div>

        <!-- Categories -->
        <section v-if="section === 'categories'" class="content-panel">
          <div class="panel-header">
            <div>
              <h2>分类管理</h2>
              <p class="panel-desc">管理导航分类</p>
            </div>
            <button v-if="editingCat === null" class="btn-primary" @click="editingCat = {}">+ 新建分类</button>
          </div>
          <div class="table-wrap">
            <div v-for="cat in store.categories" :key="cat.id" class="table-row">
              <span>{{ cat.name }}</span>
              <div class="row-actions">
                <button class="btn-link" @click="startEditCat(cat)">编辑</button>
                <button class="btn-link danger" @click="onDeleteCat(cat.id)">删除</button>
              </div>
            </div>
          </div>
          <div v-if="editingCat !== null" class="inline-form">
            <input v-model="catFormName" placeholder="分类名称" @keyup.enter="saveCat" />
            <button class="btn-primary" @click="saveCat">{{ editingCat.id ? '更新' : '创建' }}</button>
            <button class="btn-secondary" @click="editingCat = null">取消</button>
          </div>
        </section>

        <!-- Icons placeholder -->
        <IconLibrary v-else-if="section === 'icons'" />

        <!-- Background placeholder -->
        <BackgroundSettings v-else-if="section === 'background'" />

        <!-- Data management -->
        <section v-else-if="section === 'data'" class="content-panel">
          <div class="panel-header">
            <div>
              <h2>数据管理</h2>
              <p class="panel-desc">导出或导入书签数据</p>
            </div>
          </div>
          <div class="btn-row">
            <button class="btn-primary" @click="doExport">导出 JSON</button>
            <label class="btn-primary import-label">
              导入 JSON
              <input type="file" accept=".json" hidden @change="doImport" />
            </label>
          </div>
        </section>

        <!-- User management (admin only) -->
        <UserManagement v-else-if="section === 'users'" />

        <!-- Fallback -->
        <div v-else class="content-panel">
          <h2>{{ sectionTitle }}</h2>
        </div>
      </main>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref, computed } from 'vue';
import { useStore } from '@/core/store';
import type { Category } from '@/core/types';
import Sidebar from '@/ui/Sidebar.vue';
import UserManagement from './UserManagement.vue';
import IconLibrary from './IconLibrary.vue';
import BackgroundSettings from './BackgroundSettings.vue';

const store = useStore();
const section = ref('categories');

const sectionTitles: Record<string, string> = {
  categories: '分类管理',
  icons: '图标库',
  background: '背景设置',
  data: '数据管理',
  users: '用户管理',
};
const sectionTitle = computed(() => sectionTitles[section.value] || section.value);

onMounted(() => {
  store.loadData();
  store.fetchMe();
});

// Category management (copied from original settings)
const editingCat = ref<Partial<Category> | null>(null);
const catFormName = ref('');

function startEditCat(cat: Category) {
  editingCat.value = { ...cat };
  catFormName.value = cat.name;
}

async function saveCat() {
  if (!catFormName.value.trim()) return;
  const name = catFormName.value.trim();
  if (editingCat.value?.id) {
    await store.editCategory(editingCat.value.id, { name });
  } else {
    await store.addCategory({ name, sortOrder: store.categories.length });
  }
  editingCat.value = null;
  catFormName.value = '';
}

async function onDeleteCat(id: string) {
  if (confirm('确定删除此分类？')) {
    await store.removeCategory(id);
  }
}

// Import/Export
async function doExport() {
  const blob = await store.exportData();
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = 'ss-panel-export.json';
  a.click();
  URL.revokeObjectURL(url);
}

async function doImport(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  await store.importData(file);
  window.location.reload();
}
</script>

<style scoped>
.settings-shell {
  height: 100vh;
  display: flex;
  flex-direction: column;
  background: #f5f6fa;
}
.settings-topbar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 24px;
  background: white;
  border-bottom: 1px solid #eee;
}
.settings-logo {
  font-size: 18px;
  font-weight: 700;
  color: #1a73e8;
}
.settings-badge {
  font-size: 12px;
  color: #999;
}
.settings-topbar-right {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: #666;
}
.connection-dot {
  width: 8px; height: 8px;
  border-radius: 50%;
  background: #2ecc71;
}
.connection-dot.offline { background: #ccc; }
.settings-body {
  display: flex;
  flex: 1;
  overflow: hidden;
}
.settings-content {
  flex: 1;
  padding: 24px;
  overflow-y: auto;
}
.breadcrumb {
  font-size: 12px;
  color: #999;
  margin-bottom: 16px;
}
.content-panel {
  background: white;
  border-radius: 10px;
  padding: 20px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.05);
}
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}
.panel-header h2 {
  font-size: 16px;
  font-weight: 600;
  margin: 0;
}
.panel-desc {
  font-size: 12px;
  color: #999;
  margin: 2px 0 0;
}
.btn-primary {
  padding: 8px 16px;
  border: none;
  border-radius: 8px;
  background: #1a73e8;
  color: white;
  font-size: 13px;
  cursor: pointer;
}
.btn-primary:hover { background: #1557b0; }
.btn-secondary {
  padding: 8px 16px;
  border: 1px solid #ddd;
  border-radius: 8px;
  background: white;
  font-size: 13px;
  cursor: pointer;
}
.btn-link {
  background: none;
  border: none;
  color: #1a73e8;
  font-size: 13px;
  cursor: pointer;
  padding: 0;
}
.btn-link.danger { color: #e74c3c; }
.btn-row { display: flex; gap: 8px; }
.import-label { display: inline-block; cursor: pointer; }
.table-wrap {
  border: 1px solid #e8eaed;
  border-radius: 8px;
  overflow: hidden;
}
.table-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 16px;
  border-bottom: 1px solid #eee;
  font-size: 14px;
}
.table-row:last-child { border-bottom: none; }
.row-actions {
  display: flex;
  gap: 12px;
}
.inline-form {
  margin-top: 12px;
  display: flex;
  gap: 8px;
}
.inline-form input {
  flex: 1;
  padding: 8px 12px;
  border: 1px solid #ddd;
  border-radius: 8px;
  font-size: 14px;
}
</style>
```

- [ ] **Step 2: Verify build** — Will fail since placeholder components don't exist yet

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | head -20`
Expected: Errors about missing UserManagement, IconLibrary, BackgroundSettings modules (will create in next tasks)

- [ ] **Step 3: Create placeholder components for build to pass**

Create each file with minimal content — see next tasks.

- [ ] **Step 4: Commit** (after creating placeholders)

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/settings/ && git add extension/src/ui/Sidebar.vue && git commit -m "feat: rewrite settings page with sidebar layout"
```

---

### Task 18: Create placeholder components

**Files:**
- Create: `extension/src/settings/UserManagement.vue`
- Create: `extension/src/settings/IconLibrary.vue`
- Create: `extension/src/settings/BackgroundSettings.vue`

- [ ] **Step 1: Create UserManagement.vue (placeholder)**

```vue
<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>用户管理</h2>
        <p class="panel-desc">管理系统用户与角色权限</p>
      </div>
    </div>
    <p style="color:#999;padding:20px;text-align:center;">加载中...</p>
  </section>
</template>
```

- [ ] **Step 2: Create IconLibrary.vue (placeholder)**

```vue
<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>图标库</h2>
        <p class="panel-desc">管理书签图标</p>
      </div>
    </div>
    <p style="color:#999;padding:20px;text-align:center;">加载中...</p>
  </section>
</template>
```

- [ ] **Step 3: Create BackgroundSettings.vue (placeholder)**

```vue
<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>背景设置</h2>
        <p class="panel-desc">自定义新标签页背景</p>
      </div>
    </div>
    <p style="color:#999;padding:20px;text-align:center;">加载中...</p>
  </section>
</template>
```

- [ ] **Step 4: Build and verify**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | tail -5 && npx vite build 2>&1 | tail -10`
Expected: Builds without errors

- [ ] **Step 5: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/settings/ && git commit -m "feat: add placeholder components for settings sections"
```

---

### Task 19: Add icon storage to LocalDataSource

**Files:**
- Modify: `extension/src/core/datasource/local.ts`

- [ ] **Step 1: Add icons table to Dexie schema and add icon methods**

Update `SSDatabase` class:

```typescript
import type { IconEntry } from '../types';

class SSDatabase extends Dexie {
  items!: Table<NavItem, string>;
  categories!: Table<Category, string>;
  icons!: Table<IconEntry, string>;

  constructor() {
    super('SSPanel');
    this.version(2).stores({
      items: 'id, categoryId, sortOrder, title, url',
      categories: 'id, sortOrder',
      icons: 'id, domain, createdAt',
    });
  }
}
```

Add icon methods to `LocalDataSource` class:

```typescript
// Icon operations
async listIcons(): Promise<IconEntry[]> {
  return this.db.icons.orderBy('createdAt').reverse().toArray();
}

async addIcon(icon: Omit<IconEntry, 'id' | 'createdAt'>): Promise<IconEntry> {
  const entry: IconEntry = {
    ...icon,
    id: crypto.randomUUID(),
    createdAt: new Date().toISOString(),
  };
  await this.db.icons.put(entry);
  return entry;
}

async deleteIcon(id: string): Promise<void> {
  await this.db.icons.delete(id);
}

async getIconByDomain(domain: string): Promise<IconEntry | undefined> {
  return this.db.icons.where('domain').equals(domain).first();
}
```

- [ ] **Step 2: Verify build**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | tail -5`
Expected: No errors

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/core/datasource/local.ts && git commit -m "feat: add icon storage to LocalDataSource"
```

---

### Task 20: Add favicon auto-fetch to EditDialog

**Files:**
- Modify: `extension/src/ui/EditDialog.vue`

- [ ] **Step 1: Read current EditDialog.vue, add favicon fetch**

Add after the "图标地址" field in the template:

```vue
<div class="dialog-field">
  <label>图标</label>
  <div class="icon-row">
    <div class="icon-preview">
      <img v-if="form.icon && !iconFailed" :src="form.icon" @error="onIconError" />
      <span v-else class="icon-placeholder">?</span>
    </div>
    <button type="button" class="btn-fetch" @click="fetchFavicon" :disabled="fetchingIcon">
      {{ fetchingIcon ? '获取中...' : '自动获取' }}
    </button>
  </div>
</div>
```

Add script additions:

```typescript
const fetchingIcon = ref(false);
const iconFailed = ref(false);

function onIconError() {
  iconFailed.value = true;
}

async function fetchFavicon() {
  if (!form.url) return;
  fetchingIcon.value = true;
  iconFailed.value = false;
  try {
    const domain = new URL(form.url).hostname;
    // Try Google first
    let iconUrl = `https://www.google.com/s2/favicons?domain=${domain}&sz=64`;
    let res = await fetch(iconUrl);
    if (!res.ok) {
      // Fallback to site favicon
      res = await fetch(`https://${domain}/favicon.ico`);
    }
    if (res.ok) {
      const blob = await res.blob();
      const reader = new FileReader();
      const dataUrl = await new Promise<string>((resolve) => {
        reader.onload = () => resolve(reader.result as string);
        reader.readAsDataURL(blob);
      });
      form.icon = dataUrl;
    }
  } catch {
    // Silently fail — user can set icon manually
  } finally {
    fetchingIcon.value = false;
  }
}
```

Add styles inside `<style scoped>`:

```css
.icon-row {
  display: flex;
  align-items: center;
  gap: 10px;
}
.icon-preview {
  width: 48px; height: 48px;
  border-radius: 10px;
  background: #f0f0f0;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
}
.icon-preview img {
  width: 32px; height: 32px;
  object-fit: contain;
}
.icon-placeholder {
  font-size: 20px;
  font-weight: 600;
  color: #ccc;
}
.btn-fetch {
  padding: 8px 14px;
  border: 1px solid #1a73e8;
  border-radius: 8px;
  background: white;
  color: #1a73e8;
  font-size: 13px;
  cursor: pointer;
}
.btn-fetch:hover { background: #e8f0fe; }
.btn-fetch:disabled { opacity: 0.5; cursor: not-allowed; }
```

- [ ] **Step 2: Verify build**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | tail -5`
Expected: No errors

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/ui/EditDialog.vue && git commit -m "feat: add auto-fetch favicon to EditDialog"
```

---

### Task 21: Build IconLibrary component

**Files:**
- Modify: `extension/src/settings/IconLibrary.vue`

- [ ] **Step 1: Implement full IconLibrary.vue**

```vue
<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>图标库</h2>
        <p class="panel-desc">管理书签图标，支持自动缓存和自定义上传</p>
      </div>
      <label class="btn-primary upload-label">
        + 上传图标
        <input type="file" accept="image/*" hidden @change="onUpload" />
      </label>
    </div>

    <div v-if="icons.length === 0" class="empty-hint">暂无图标，添加书签时自动获取的图标会出现在这里</div>

    <div class="icon-grid">
      <div v-for="icon in icons" :key="icon.id" class="icon-card" :title="icon.domain || '自定义'">
        <img :src="icon.dataUrl" class="icon-thumb" />
        <div class="icon-meta">
          <span class="icon-domain">{{ icon.domain || '自定义上传' }}</span>
          <button class="btn-link danger" @click="removeIcon(icon.id)">删除</button>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import type { IconEntry } from '@/core/types';

const icons = ref<IconEntry[]>([]);

onMounted(async () => {
  // Load from local datasource
  const { LocalDataSource } = await import('@/core/datasource/local');
  const ds = new LocalDataSource();
  icons.value = await ds.listIcons();
});

async function removeIcon(id: string) {
  if (!confirm('确定删除此图标？')) return;
  const { LocalDataSource } = await import('@/core/datasource/local');
  const ds = new LocalDataSource();
  await ds.deleteIcon(id);
  icons.value = icons.value.filter((i) => i.id !== id);
}

async function onUpload(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file || file.size > 500 * 1024) {
    alert('文件大小不能超过 500KB');
    return;
  }
  const reader = new FileReader();
  reader.onload = async () => {
    const dataUrl = reader.result as string;
    const entry: IconEntry = {
      id: crypto.randomUUID(),
      dataUrl,
      isCustom: true,
      createdAt: new Date().toISOString(),
    };
    const { LocalDataSource } = await import('@/core/datasource/local');
    const ds = new LocalDataSource();
    const created = await ds.addIcon(entry);
    icons.value.unshift(created);
  };
  reader.readAsDataURL(file);
}
</script>

<style scoped>
.content-panel {
  background: white;
  border-radius: 10px;
  padding: 20px;
  box-shadow: 0 1px 3px rgba(0,0,0,0.05);
}
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 16px;
}
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: #999; margin: 2px 0 0; }
.btn-primary {
  padding: 8px 16px; border: none; border-radius: 8px;
  background: #1a73e8; color: white; font-size: 13px; cursor: pointer;
}
.upload-label { display: inline-block; cursor: pointer; }
.empty-hint { text-align: center; color: #999; padding: 32px 0; font-size: 14px; }
.icon-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(120px, 1fr)); gap: 10px; }
.icon-card {
  border: 1px solid #eee; border-radius: 10px;
  padding: 12px; text-align: center;
}
.icon-thumb { width: 40px; height: 40px; object-fit: contain; margin-bottom: 6px; }
.icon-meta { font-size: 11px; }
.icon-domain { color: #999; display: block; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.btn-link { background: none; border: none; padding: 2px 0; cursor: pointer; font-size: 11px; }
.btn-link.danger { color: #e74c3c; }
</style>
```

- [ ] **Step 2: Verify build**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | tail -5 && npx vite build 2>&1 | tail -5`
Expected: Builds without errors

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/settings/IconLibrary.vue && git commit -m "feat: implement icon library with upload and grid view"
```

---

### Task 22: Implement UserManagement component

**Files:**
- Modify: `extension/src/settings/UserManagement.vue`

- [ ] **Step 1: Implement full UserManagement.vue**

```vue
<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>用户管理</h2>
        <p class="panel-desc">管理系统用户与角色权限</p>
      </div>
      <button class="btn-primary" @click="openCreate">+ 新建用户</button>
    </div>

    <div class="table-wrap">
      <div class="table-header">
        <span>用户名</span><span>角色</span><span>状态</span><span>创建时间</span><span>操作</span>
      </div>
      <div v-for="u in users" :key="u.id" class="table-row">
        <span class="username">{{ u.username }}</span>
        <span><span class="tag" :class="u.role">{{ u.role }}</span></span>
        <span><span class="tag" :class="u.disabled ? 'disabled' : 'active'">{{ u.disabled ? '已禁用' : '正常' }}</span></span>
        <span class="date">{{ u.createdAt.slice(0, 10) }}</span>
        <div class="row-actions">
          <button class="btn-link" @click="openEdit(u)">编辑</button>
          <button v-if="u.username !== store.auth.username" class="btn-link danger" @click="onDelete(u.id)">删除</button>
        </div>
      </div>
      <div v-if="users.length === 0" class="empty-hint">暂无用户</div>
    </div>

    <!-- Edit/Create Dialog -->
    <div v-if="showDialog" class="dialog-overlay" @click.self="showDialog = false">
      <div class="dialog">
        <h3>{{ editingUser ? '编辑用户' : '新建用户' }}</h3>
        <div class="dialog-field">
          <label>用户名</label>
          <input v-model="form.username" placeholder="请输入用户名" />
        </div>
        <div class="dialog-field">
          <label>{{ editingUser ? '新密码（留空不修改）' : '密码' }}</label>
          <input v-model="form.password" type="password" :placeholder="editingUser ? '留空则不修改密码' : '至少6位'" />
        </div>
        <div class="dialog-field">
          <label>角色</label>
          <select v-model="form.role">
            <option value="user">user</option>
            <option value="admin">admin</option>
          </select>
        </div>
        <div v-if="editingUser" class="dialog-field">
          <label>状态</label>
          <label class="checkbox-label">
            <input type="checkbox" v-model="form.disabled" /> 禁用账号
          </label>
        </div>
        <div class="dialog-actions">
          <button class="btn-secondary" @click="showDialog = false">取消</button>
          <button class="btn-primary" @click="onSave">{{ editingUser ? '保存更改' : '创建用户' }}</button>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue';
import { useStore } from '@/core/store';
import type { UserInfo } from '@/core/types';

const store = useStore();
const users = ref<UserInfo[]>([]);
const showDialog = ref(false);
const editingUser = ref<UserInfo | null>(null);

const form = reactive({
  username: '',
  password: '',
  role: 'user',
  disabled: false,
});

const headers = (): Record<string, string> => ({
  'Content-Type': 'application/json',
  'Authorization': `Bearer ${store.auth.token}`,
});

async function fetchUsers() {
  const res = await fetch(`${store.settings.backendUrl}/api/admin/users`, { headers: headers() });
  if (res.ok) users.value = await res.json();
}

function openCreate() {
  editingUser.value = null;
  form.username = '';
  form.password = '';
  form.role = 'user';
  form.disabled = false;
  showDialog.value = true;
}

function openEdit(u: UserInfo) {
  editingUser.value = u;
  form.username = u.username;
  form.password = '';
  form.role = u.role;
  form.disabled = u.disabled;
  showDialog.value = true;
}

async function onSave() {
  if (!form.username.trim()) return;
  const body: Record<string, any> = { username: form.username.trim() };
  if (form.password) body.password = form.password;
  body.role = form.role;
  if (editingUser.value) body.disabled = form.disabled;

  if (editingUser.value) {
    await fetch(`${store.settings.backendUrl}/api/admin/users/${editingUser.value.id}`, {
      method: 'PUT', headers: headers(), body: JSON.stringify(body),
    });
  } else {
    await fetch(`${store.settings.backendUrl}/api/admin/users`, {
      method: 'POST', headers: headers(), body: JSON.stringify(body),
    });
  }
  showDialog.value = false;
  await fetchUsers();
}

async function onDelete(id: string) {
  if (!confirm('确定删除此用户？')) return;
  await fetch(`${store.settings.backendUrl}/api/admin/users/${id}`, {
    method: 'DELETE', headers: headers(),
  });
  await fetchUsers();
}

onMounted(fetchUsers);
</script>

<style scoped>
.content-panel { background: white; border-radius: 10px; padding: 20px; box-shadow: 0 1px 3px rgba(0,0,0,0.05); }
.panel-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px; }
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: #999; margin: 2px 0 0; }
.btn-primary { padding: 8px 16px; border: none; border-radius: 8px; background: #1a73e8; color: white; font-size: 13px; cursor: pointer; }
.btn-secondary { padding: 8px 16px; border: 1px solid #ddd; border-radius: 8px; background: white; font-size: 13px; cursor: pointer; }
.btn-link { background: none; border: none; color: #1a73e8; font-size: 13px; cursor: pointer; }
.btn-link.danger { color: #e74c3c; }
.table-wrap { border: 1px solid #e8eaed; border-radius: 8px; overflow: hidden; }
.table-header { display: grid; grid-template-columns: 2fr 1fr 1fr 1fr 1fr; padding: 10px 16px; background: #f8f9fa; font-size: 12px; font-weight: 600; color: #5f6368; }
.table-row { display: grid; grid-template-columns: 2fr 1fr 1fr 1fr 1fr; padding: 12px 16px; font-size: 13px; align-items: center; border-top: 1px solid #eee; }
.username { font-weight: 500; }
.date { color: #999; font-size: 12px; }
.row-actions { display: flex; gap: 8px; }
.tag { padding: 2px 10px; border-radius: 10px; font-size: 11px; }
.tag.admin { background: #e8f0fe; color: #1a73e8; }
.tag.user { background: #f0f0f0; color: #666; }
.tag.active { background: #e6f4ea; color: #1e8e3e; }
.tag.disabled { background: #fce8e6; color: #c5221f; }
.empty-hint { text-align: center; color: #999; padding: 32px 0; font-size: 14px; }

.dialog-overlay { position: fixed; inset: 0; background: rgba(0,0,0,0.4); display: flex; align-items: center; justify-content: center; z-index: 100; }
.dialog { background: white; border-radius: 14px; padding: 24px; width: 420px; box-shadow: 0 8px 32px rgba(0,0,0,0.2); }
.dialog h3 { margin: 0 0 16px; font-size: 18px; }
.dialog-field { margin-bottom: 12px; }
.dialog-field label { display: block; font-size: 13px; color: #666; margin-bottom: 4px; }
.dialog-field input, .dialog-field select { width: 100%; padding: 8px 12px; border: 1px solid #ddd; border-radius: 8px; font-size: 14px; box-sizing: border-box; }
.dialog-actions { display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; }
.checkbox-label { display: flex; align-items: center; gap: 6px; font-size: 14px; cursor: pointer; }
.checkbox-label input { width: auto; }
</style>
```

- [ ] **Step 2: Verify build**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | tail -5 && npx vite build 2>&1 | tail -5`
Expected: Builds without errors

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/settings/UserManagement.vue && git commit -m "feat: implement user management with CRUD dialog"
```

---

### Task 23: Implement BackgroundSettings component

**Files:**
- Modify: `extension/src/settings/BackgroundSettings.vue`

- [ ] **Step 1: Implement full BackgroundSettings.vue**

```vue
<template>
  <section class="content-panel">
    <div class="panel-header">
      <div>
        <h2>背景设置</h2>
        <p class="panel-desc">自定义新标签页背景样式</p>
      </div>
    </div>

    <div class="setting-group">
      <label class="setting-label">背景类型</label>
      <div class="type-tabs">
        <button v-for="t in types" :key="t.key" class="type-tab"
          :class="{ active: bg.type === t.key }" @click="bg.type = t.key; save()">{{ t.label }}</button>
      </div>
    </div>

    <div v-if="bg.type === 'preset'" class="setting-group">
      <label class="setting-label">预设背景</label>
      <div class="preset-grid">
        <div v-for="p in PRESET_BACKGROUNDS" :key="p.id"
          class="preset-item"
          :class="{ selected: bg.presetId === p.id }"
          :style="{ background: p.css }"
          :title="p.name"
          @click="bg.presetId = p.id; save()"
        >
          <span class="preset-name">{{ p.name }}</span>
          <span v-if="bg.presetId === p.id" class="preset-check">✓</span>
        </div>
      </div>
    </div>

    <div v-if="bg.type === 'custom'" class="setting-group">
      <label class="setting-label">自定义背景图</label>
      <div class="custom-upload">
        <label class="btn-primary upload-label">
          选择图片
          <input type="file" accept="image/*" hidden @change="onCustomUpload" />
        </label>
        <span v-if="bg.customDataUrl" class="upload-hint">已上传背景图</span>
      </div>
    </div>

    <div class="setting-group">
      <label class="setting-label">毛玻璃效果</label>
      <div class="toggle-row">
        <span>{{ bg.glassEffect ? '已开启' : '已关闭' }}</span>
        <label class="toggle-switch">
          <input type="checkbox" v-model="bg.glassEffect" @change="save" />
          <span class="toggle-slider"></span>
        </label>
      </div>
    </div>

    <div class="setting-group">
      <label class="setting-label">背景透明度</label>
      <div class="slider-row">
        <input type="range" min="20" max="100" v-model.number="opacityPercent" @input="onOpacityChange" />
        <span class="slider-value">{{ opacityPercent }}%</span>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { reactive, ref, onMounted } from 'vue';
import { PRESET_BACKGROUNDS, type BackgroundSettings } from '@/core/types';

const types = [
  { key: 'none', label: '无背景' },
  { key: 'preset', label: '预设背景' },
  { key: 'custom', label: '自定义' },
] as const;

const BG_KEY = 'ss-panel-background';

const bg = reactive<BackgroundSettings>({
  type: 'none',
  glassEffect: false,
  opacity: 1.0,
});

const opacityPercent = ref(100);

onMounted(() => {
  const saved = localStorage.getItem(BG_KEY);
  if (saved) {
    try {
      const parsed = JSON.parse(saved);
      Object.assign(bg, parsed);
      opacityPercent.value = Math.round((bg.opacity || 1.0) * 100);
    } catch { /* ignore */ }
  }
});

function save() {
  localStorage.setItem(BG_KEY, JSON.stringify({ ...bg }));
  // Also apply glass effect CSS to the html element for global access
  const root = document.documentElement;
  if (bg.glassEffect) {
    root.style.setProperty('--glass-blur', '12px');
    root.style.setProperty('--glass-bg', 'rgba(255, 255, 255, 0.25)');
    root.style.setProperty('--glass-border', 'rgba(255, 255, 255, 0.3)');
  } else {
    root.style.setProperty('--glass-blur', '0px');
    root.style.setProperty('--glass-bg', 'rgba(255, 255, 255, 1)');
    root.style.setProperty('--glass-border', 'rgba(0, 0, 0, 0.1)');
  }
}

function onOpacityChange() {
  bg.opacity = opacityPercent.value / 100;
  save();
}

function onCustomUpload(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file || file.size > 5 * 1024 * 1024) {
    alert('图片大小不能超过 5MB');
    return;
  }
  const reader = new FileReader();
  reader.onload = () => {
    bg.customDataUrl = reader.result as string;
    save();
  };
  reader.readAsDataURL(file);
}
</script>

<style scoped>
.content-panel { background: white; border-radius: 10px; padding: 20px; box-shadow: 0 1px 3px rgba(0,0,0,0.05); }
.panel-header { margin-bottom: 20px; }
.panel-header h2 { font-size: 16px; font-weight: 600; margin: 0; }
.panel-desc { font-size: 12px; color: #999; margin: 2px 0 0; }
.setting-group { margin-bottom: 20px; }
.setting-label { display: block; font-size: 14px; font-weight: 500; color: #333; margin-bottom: 8px; }
.type-tabs { display: flex; gap: 8px; }
.type-tab {
  padding: 6px 16px; border: 1px solid #ddd; border-radius: 8px;
  background: white; font-size: 13px; cursor: pointer;
}
.type-tab.active { border-color: #1a73e8; color: #1a73e8; background: #e8f0fe; }
.preset-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(100px, 1fr)); gap: 8px; }
.preset-item {
  height: 64px; border-radius: 10px;
  display: flex; align-items: center; justify-content: center;
  position: relative; cursor: pointer; border: 2px solid transparent;
}
.preset-item.selected { border-color: #1a73e8; }
.preset-name { color: white; font-size: 12px; font-weight: 500; text-shadow: 0 1px 2px rgba(0,0,0,0.5); }
.preset-check { position: absolute; top: 4px; right: 6px; color: white; font-size: 14px; }
.custom-upload { display: flex; align-items: center; gap: 12px; }
.upload-label { display: inline-block; cursor: pointer; }
.upload-hint { font-size: 13px; color: #999; }
.toggle-row { display: flex; align-items: center; gap: 12px; font-size: 13px; }
.toggle-switch { position: relative; width: 44px; height: 24px; }
.toggle-switch input { opacity: 0; width: 0; height: 0; }
.toggle-slider {
  position: absolute; inset: 0; background: #ccc; border-radius: 12px; cursor: pointer; transition: 0.2s;
}
.toggle-slider::before {
  content: ''; position: absolute; height: 18px; width: 18px;
  left: 3px; bottom: 3px; background: white; border-radius: 50%; transition: 0.2s;
}
.toggle-switch input:checked + .toggle-slider { background: #1a73e8; }
.toggle-switch input:checked + .toggle-slider::before { transform: translateX(20px); }
.slider-row { display: flex; align-items: center; gap: 12px; }
.slider-row input[type="range"] { flex: 1; }
.slider-value { font-size: 13px; color: #666; min-width: 40px; }
.btn-primary {
  padding: 8px 16px; border: none; border-radius: 8px;
  background: #1a73e8; color: white; font-size: 13px; cursor: pointer;
}
</style>
```

- [ ] **Step 2: Verify build**

Run: `cd extension && npx vue-tsc --noEmit 2>&1 | tail -5 && npx vite build 2>&1 | tail -5`
Expected: Builds without errors

- [ ] **Step 3: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/settings/BackgroundSettings.vue && git commit -m "feat: implement background settings with presets, upload, and glass effect toggle"
```

---

### Task 24: Apply glass effect styles to newtab cards

**Files:**
- Modify: `extension/src/ui/CategorySection.vue`
- Modify: `extension/src/ui/NavCard.vue`

- [ ] **Step 1: Add CSS custom property usage to CategorySection**

Add to `<style scoped>` in `CategorySection.vue`:
No template changes needed — just add a wrapper class. Wrap the `<section>` content (the grid) in a `<div>` to apply glass when enabled:

Wait, the glass effect should apply to the main content area of the newtab page. Let's apply it directly in App.vue's style block. Read `extension/src/newtab/App.vue` and add:

```css
/* In App.vue <style> block, add after existing styles */
.content-glass {
  background: var(--glass-bg, rgba(255, 255, 255, 1));
  backdrop-filter: blur(var(--glass-blur, 0px));
  border-radius: 16px;
  border: 1px solid var(--glass-border, transparent);
  padding: 20px;
}
```

Apply this class to the main content wrapper (the area below top bar in newtab). In `App.vue` template, wrap the logged-in content area:

```vue
<div v-if="store.isLoggedIn" class="content-glass">
  <!-- existing template content -->
</div>
```

- [ ] **Step 2: Verify build**

Run: `cd extension && npx vite build 2>&1 | tail -5`
Expected: Builds without errors

- [ ] **Step 3: Final verification — full build**

Run: `cd extension && npm run build 2>&1 | tail -10`
Expected: Compiles and builds successfully

- [ ] **Step 4: Commit**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add extension/src/newtab/App.vue && git commit -m "feat: apply glass effect styles to newtab content area"
```

---

### Task 25: Full integration build and verification

- [ ] **Step 1: Build backend**

Run: `cd server && cargo build 2>&1 | tail -5`
Expected: Compiles without errors

- [ ] **Step 2: Build extension**

Run: `cd extension && npm run build 2>&1 | tail -10`
Expected: Compiles and builds to dist/

- [ ] **Step 3: Run backend and test health endpoint**

Run: `cd server && cargo run &` then `curl http://localhost:3000/health`
Expected: `OK`

- [ ] **Step 4: Test login flow**

Run: `curl -X POST http://localhost:3000/api/auth/login -H 'Content-Type: application/json' -d '{"username":"admin","password":"admin123"}'`
Expected: Returns `{ "token": "...", "role": "admin" }`

- [ ] **Step 5: Test admin user management**

Save the token from login, then:
Run: `curl http://localhost:3000/api/admin/users -H 'Authorization: Bearer <token>'`
Expected: Returns JSON array of users

- [ ] **Step 6: Load extension in Chrome**

- Open `chrome://extensions`
- Enable Developer mode
- Load unpacked from `extension/dist/`
- Open a new tab: login form should appear
- Login with admin/admin123
- Navigate to settings page: sidebar layout with all sections should appear

- [ ] **Step 7: Commit final fixes & cleanup**

```bash
cd /Users/nash/code/claude-project/ss-panel && git add -A && git diff --cached --stat && git commit -m "feat: complete auth, icons, and background system integration"
```
