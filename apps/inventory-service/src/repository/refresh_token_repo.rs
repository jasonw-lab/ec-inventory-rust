//! Refresh token repository implementation.

use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
};
use uuid::Uuid;

use crate::domain::RefreshToken;
use crate::infrastructure::persistence::entity::refresh_tokens;

use super::error::RepositoryError;

/// Refresh token repository trait.
#[async_trait]
pub trait RefreshTokenRepository: Send + Sync {
    /// Finds a refresh token by its hash.
    async fn find_by_hash(&self, token_hash: &str) -> Result<Option<RefreshToken>, RepositoryError>;

    /// Creates a new refresh token.
    async fn create(&self, token: &RefreshToken) -> Result<(), RepositoryError>;

    /// Revokes a refresh token by its hash.
    async fn revoke(&self, token_hash: &str) -> Result<(), RepositoryError>;

    /// Revokes all refresh tokens for a user.
    async fn revoke_all_for_user(&self, user_id: Uuid) -> Result<u64, RepositoryError>;

    /// Deletes expired tokens (cleanup).
    async fn delete_expired(&self) -> Result<u64, RepositoryError>;
}

/// Refresh token repository implementation.
pub struct RefreshTokenRepositoryImpl {
    db: DatabaseConnection,
}

impl RefreshTokenRepositoryImpl {
    /// Creates a new refresh token repository.
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn model_to_domain(model: refresh_tokens::Model) -> Result<RefreshToken, RepositoryError> {
        let user_id = Uuid::parse_str(&model.user_id).map_err(|e| {
            RepositoryError::DataIntegrity(format!("invalid refresh_tokens.user_id UUID: {e}"))
        })?;

        Ok(RefreshToken {
            token_hash: model.token_hash,
            user_id,
            expires_at: Utc.from_utc_datetime(&model.expires_at),
            created_at: Utc.from_utc_datetime(&model.created_at),
            is_revoked: model.is_revoked,
            revoked_at: model.revoked_at.map(|dt| Utc.from_utc_datetime(&dt)),
        })
    }
}

#[async_trait]
impl RefreshTokenRepository for RefreshTokenRepositoryImpl {
    async fn find_by_hash(&self, token_hash: &str) -> Result<Option<RefreshToken>, RepositoryError> {
        let model = refresh_tokens::Entity::find_by_id(token_hash.to_string())
            .one(&self.db)
            .await?;

        match model {
            Some(m) => Ok(Some(Self::model_to_domain(m)?)),
            None => Ok(None),
        }
    }

    async fn create(&self, token: &RefreshToken) -> Result<(), RepositoryError> {
        let active_model = refresh_tokens::ActiveModel {
            token_hash: Set(token.token_hash.clone()),
            user_id: Set(token.user_id.to_string()),
            expires_at: Set(token.expires_at.naive_utc()),
            created_at: Set(token.created_at.naive_utc()),
            is_revoked: Set(token.is_revoked),
            revoked_at: Set(token.revoked_at.map(|dt| dt.naive_utc())),
        };

        active_model.insert(&self.db).await?;
        Ok(())
    }

    async fn revoke(&self, token_hash: &str) -> Result<(), RepositoryError> {
        let now = Utc::now().naive_utc();

        refresh_tokens::Entity::update_many()
            .col_expr(
                refresh_tokens::Column::IsRevoked,
                sea_orm::sea_query::Expr::value(true),
            )
            .col_expr(
                refresh_tokens::Column::RevokedAt,
                sea_orm::sea_query::Expr::value(now),
            )
            .filter(refresh_tokens::Column::TokenHash.eq(token_hash))
            .exec(&self.db)
            .await?;

        Ok(())
    }

    async fn revoke_all_for_user(&self, user_id: Uuid) -> Result<u64, RepositoryError> {
        let now = Utc::now().naive_utc();

        let result = refresh_tokens::Entity::update_many()
            .col_expr(
                refresh_tokens::Column::IsRevoked,
                sea_orm::sea_query::Expr::value(true),
            )
            .col_expr(
                refresh_tokens::Column::RevokedAt,
                sea_orm::sea_query::Expr::value(now),
            )
            .filter(refresh_tokens::Column::UserId.eq(user_id.to_string()))
            .filter(refresh_tokens::Column::IsRevoked.eq(false))
            .exec(&self.db)
            .await?;

        Ok(result.rows_affected)
    }

    async fn delete_expired(&self) -> Result<u64, RepositoryError> {
        let now = Utc::now().naive_utc();

        let result = refresh_tokens::Entity::delete_many()
            .filter(refresh_tokens::Column::ExpiresAt.lt(now))
            .exec(&self.db)
            .await?;

        Ok(result.rows_affected)
    }
}
