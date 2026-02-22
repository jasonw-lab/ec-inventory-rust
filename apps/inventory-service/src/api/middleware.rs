//! Custom middleware for the API layer.
//!
//! This module provides authentication and authorization middleware.

use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};

use crate::auth::{AuthError, AuthProvider};
use crate::domain::{AuthClaims, Role};

use super::dto::ErrorResponse;
use super::routes::AppState;

/// Extracts and validates JWT claims from the Authorization header.
#[axum::async_trait]
impl FromRequestParts<AppState> for AuthClaims {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        // Get Authorization header
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| {
                let body = ErrorResponse::new("UNAUTHORIZED", "Missing Authorization header");
                (StatusCode::UNAUTHORIZED, Json(body)).into_response()
            })?;

        // Extract Bearer token
        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| {
                let body = ErrorResponse::new("UNAUTHORIZED", "Invalid Authorization header format");
                (StatusCode::UNAUTHORIZED, Json(body)).into_response()
            })?;

        // Validate token
        let claims = state
            .auth_provider
            .validate_access_token(token)
            .map_err(|e| {
                let (code, message) = match e {
                    AuthError::TokenExpired => ("TOKEN_EXPIRED", "Token has expired".to_string()),
                    AuthError::InvalidToken(msg) => ("INVALID_TOKEN", msg),
                    _ => ("UNAUTHORIZED", e.to_string()),
                };
                let body = ErrorResponse::new(code, message);
                (StatusCode::UNAUTHORIZED, Json(body)).into_response()
            })?;

        // Check if token is blacklisted
        let is_blacklisted = state
            .auth_provider
            .is_blacklisted(&claims.jti)
            .await
            .unwrap_or(false);

        if is_blacklisted {
            let body = ErrorResponse::new("TOKEN_REVOKED", "Token has been revoked");
            return Err((StatusCode::UNAUTHORIZED, Json(body)).into_response());
        }

        Ok(claims)
    }
}

/// Middleware that requires a specific role.
#[allow(dead_code)]
pub fn require_role(required_role: Role) -> impl Fn(AuthClaims) -> Result<(), Response> + Clone {
    move |claims: AuthClaims| {
        if claims.role == required_role || claims.role == Role::Admin {
            Ok(())
        } else {
            let body = ErrorResponse::new(
                "FORBIDDEN",
                format!("Required role: {}", required_role),
            );
            Err((StatusCode::FORBIDDEN, Json(body)).into_response())
        }
    }
}

/// Helper to check if user has admin role.
#[allow(dead_code)]
pub fn require_admin(claims: &AuthClaims) -> Result<(), Response> {
    if claims.role == Role::Admin {
        Ok(())
    } else {
        let body = ErrorResponse::new("FORBIDDEN", "Admin access required");
        Err((StatusCode::FORBIDDEN, Json(body)).into_response())
    }
}
