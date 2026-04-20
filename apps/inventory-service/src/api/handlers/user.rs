//! User profile handlers.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use validator::Validate;
use uuid::Uuid;

use crate::api::dto::{
    ChangePasswordRequest, ChangePasswordResponse, CreateUserRequest, CreateUserResponse,
    ResetUserPasswordRequest, ResetUserPasswordResponse, UpdateUserRequest, UpdateUserResponse,
    UserListItem, UserListQuery, UserListResponse, UserPagination, UserProfileResponse,
    parse_create_role, parse_mutable_role,
};
use crate::api::error::ApiError;
use crate::api::routes::AppState;
use crate::domain::{AuthClaims, Role};
use crate::repository::UserListQuery as RepoUserListQuery;

/// GET /v1/admin/users/me
/// Gets the current user's profile.
pub async fn handle_get_me(
    State(state): State<AppState>,
    claims: AuthClaims,
) -> Result<Json<UserProfileResponse>, ApiError> {
    let user_info = state
        .auth_service
        .get_me(claims.sub)
        .await
        .map_err(ApiError::from)?;

    let response = UserProfileResponse {
        id: user_info.id,
        username: user_info.username,
        role: user_info.role.to_string(),
        created_at: user_info.created_at,
        last_login_at: user_info.last_login_at,
    };

    Ok(Json(response))
}

/// PUT /v1/admin/users/me/password
/// Changes the current user's password.
pub async fn handle_change_password(
    State(state): State<AppState>,
    claims: AuthClaims,
    Json(req): Json<ChangePasswordRequest>,
) -> Result<(StatusCode, Json<ChangePasswordResponse>), ApiError> {
    // Validate request
    req.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let result = state
        .auth_service
        .change_password(claims.sub, &req.current_password, &req.new_password)
        .await
        .map_err(ApiError::from)?;

    let response = ChangePasswordResponse {
        message: "Password changed successfully".to_string(),
        sessions_invalidated: result.sessions_invalidated,
    };

    Ok((StatusCode::OK, Json(response)))
}

/// GET /v1/admin/users
/// Gets the list of users (admin only).
pub async fn handle_list_users(
    State(state): State<AppState>,
    claims: AuthClaims,
    Query(query): Query<UserListQuery>,
) -> Result<Json<UserListResponse>, ApiError> {
    // Check admin permission
    if claims.role != Role::Admin {
        return Err(ApiError::Forbidden("Admin access required".to_string()));
    }

    // Parse role filter
    let role_filter = if let Some(role_str) = &query.role {
        if role_str.is_empty() {
            None
        } else {
            Some(role_str.parse::<Role>().map_err(|e| {
                ApiError::ValidationError(format!("Invalid role: {e}"))
            })?)
        }
    } else {
        None
    };

    let repo_query = RepoUserListQuery {
        role: role_filter,
        is_active: query.is_active,
        page: query.page,
        per_page: query.per_page,
    };

    let result = state
        .auth_service
        .list_users(repo_query)
        .await
        .map_err(ApiError::from)?;

    let items: Vec<UserListItem> = result
        .users
        .into_iter()
        .map(|u| UserListItem {
            id: u.id,
            username: u.username,
            role: u.role.to_string(),
            is_active: u.is_active,
            created_at: u.created_at,
            updated_at: u.updated_at,
            last_login_at: u.last_login_at,
        })
        .collect();

    let total_pages = if result.per_page > 0 {
        (result.total + result.per_page - 1) / result.per_page
    } else {
        0
    };

    Ok(Json(UserListResponse {
        items,
        pagination: UserPagination {
            current_page: result.page,
            per_page: result.per_page,
            total_items: result.total,
            total_pages,
        },
    }))
}

/// POST /v1/admin/users
/// Creates a new user (admin only).
pub async fn handle_create_user(
    State(state): State<AppState>,
    claims: AuthClaims,
    Json(req): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<CreateUserResponse>), ApiError> {
    if claims.role != Role::Admin {
        return Err(ApiError::Forbidden("Admin access required".to_string()));
    }

    req.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let role = parse_create_role(&req.role).map_err(ApiError::ValidationError)?;

    let user = state
        .auth_service
        .create_user(&req.username, &req.password, role)
        .await
        .map_err(ApiError::from)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateUserResponse {
            id: user.id,
            username: user.username,
            role: user.role.to_string(),
            is_active: user.is_active,
            created_at: user.created_at,
        }),
    ))
}

/// PUT /v1/admin/users/{id}
/// Updates a user (admin only).
pub async fn handle_update_user(
    State(state): State<AppState>,
    claims: AuthClaims,
    Path(user_id): Path<Uuid>,
    Json(req): Json<UpdateUserRequest>,
) -> Result<Json<UpdateUserResponse>, ApiError> {
    if claims.role != Role::Admin {
        return Err(ApiError::Forbidden("Admin access required".to_string()));
    }

    // demo ユーザーは ADMIN ユーザーを更新不可
    if claims.username == "demo" {
        let target = state
            .auth_service
            .get_me(user_id)
            .await
            .map_err(ApiError::from)?;
        if target.role == Role::Admin {
            return Err(ApiError::Forbidden(
                "demo user cannot modify admin users".to_string(),
            ));
        }
    }

    req.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let role = match req.role.as_deref() {
        None => None,
        Some(s) if s.is_empty() => None,
        Some(s) => Some(parse_mutable_role(s).map_err(ApiError::ValidationError)?),
    };

    let updated = state
        .auth_service
        .update_user(claims.sub, user_id, role, req.is_active)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(UpdateUserResponse {
        id: updated.id,
        username: updated.username,
        role: updated.role.to_string(),
        is_active: updated.is_active,
        updated_at: updated.updated_at,
    }))
}

/// PUT /v1/admin/users/{id}/password
/// Resets a user's password (admin only).
pub async fn handle_reset_user_password(
    State(state): State<AppState>,
    claims: AuthClaims,
    Path(user_id): Path<Uuid>,
    Json(req): Json<ResetUserPasswordRequest>,
) -> Result<(StatusCode, Json<ResetUserPasswordResponse>), ApiError> {
    if claims.role != Role::Admin {
        return Err(ApiError::Forbidden("Admin access required".to_string()));
    }

    // demo ユーザーは ADMIN ユーザーのパスワードリセット不可
    if claims.username == "demo" {
        let target = state
            .auth_service
            .get_me(user_id)
            .await
            .map_err(ApiError::from)?;
        if target.role == Role::Admin {
            return Err(ApiError::Forbidden(
                "demo user cannot reset admin user passwords".to_string(),
            ));
        }
    }

    req.validate()
        .map_err(|e| ApiError::ValidationError(e.to_string()))?;

    let sessions_invalidated = state
        .auth_service
        .reset_user_password(user_id, &req.new_password)
        .await
        .map_err(ApiError::from)?;

    Ok((
        StatusCode::OK,
        Json(ResetUserPasswordResponse {
            message: "Password reset successfully".to_string(),
            user_id,
            sessions_invalidated,
        }),
    ))
}
