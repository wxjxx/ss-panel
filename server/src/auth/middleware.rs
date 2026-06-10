use axum::{
    Extension,
    extract::Request,
    http::{StatusCode, header},
    middleware::Next,
    response::Response,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

const ACCESS_TOKEN_TTL_MINUTES: i64 = 30;
const REFRESH_TOKEN_TTL_DAYS: i64 = 30;
const TOKEN_TYPE_ACCESS: &str = "access";
const TOKEN_TYPE_REFRESH: &str = "refresh";

#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub token_type: String,
    pub exp: usize,
}

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub role: String,
}

#[derive(Clone)]
pub struct JwtSecret(pub String);

pub struct TokenPair {
    pub token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

fn encode_claims(
    user_id: &str,
    role: &str,
    token_type: &str,
    exp: chrono::DateTime<Utc>,
    secret: &str,
) -> Result<String, AppError> {
    let claims = Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        token_type: token_type.to_string(),
        exp: exp.timestamp() as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|_| AppError::Auth("Failed to create token".into()))
}

pub fn create_token_pair(
    user_id: String,
    role: String,
    secret: &str,
) -> Result<TokenPair, AppError> {
    let access_exp = Utc::now() + Duration::minutes(ACCESS_TOKEN_TTL_MINUTES);
    let refresh_exp = Utc::now() + Duration::days(REFRESH_TOKEN_TTL_DAYS);
    let token = encode_claims(&user_id, &role, TOKEN_TYPE_ACCESS, access_exp, secret)?;
    let refresh_token = encode_claims(&user_id, &role, TOKEN_TYPE_REFRESH, refresh_exp, secret)?;

    Ok(TokenPair {
        token,
        refresh_token,
        expires_at: access_exp.timestamp_millis(),
    })
}

pub fn decode_refresh_token(token: &str, secret: &str) -> Result<Claims, AppError> {
    let mut validation = Validation::default();
    validation.algorithms = vec![Algorithm::HS256];

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AppError::Auth("Invalid or expired refresh token".into()))?;

    if token_data.claims.token_type != TOKEN_TYPE_REFRESH {
        return Err(AppError::Auth("Invalid refresh token".into()));
    }

    Ok(token_data.claims)
}

pub async fn auth_middleware(
    Extension(secret): Extension<JwtSecret>,
    mut req: Request,
    next: Next,
) -> Result<Response, (StatusCode, axum::Json<serde_json::Value>)> {
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));

    let token = match token {
        Some(t) => t,
        None => {
            return Err((
                StatusCode::UNAUTHORIZED,
                axum::Json(serde_json::json!({ "error": "Missing authorization header" })),
            ));
        }
    };

    let mut validation = Validation::default();
    validation.algorithms = vec![Algorithm::HS256];

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.0.as_bytes()),
        &validation,
    )
    .map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({ "error": "Invalid or expired token" })),
        )
    })?;

    if token_data.claims.token_type != TOKEN_TYPE_ACCESS {
        return Err((
            StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({ "error": "Invalid token type" })),
        ));
    }

    let user_id = Uuid::parse_str(&token_data.claims.sub).map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({ "error": "Invalid token claims" })),
        )
    })?;

    req.extensions_mut().insert(AuthUser {
        user_id,
        role: token_data.claims.role.clone(),
    });
    Ok(next.run(req).await)
}
