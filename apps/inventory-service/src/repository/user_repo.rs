//! User repository implementation.

use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, DatabaseTransaction, EntityTrait,
    PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};
use uuid::Uuid;

use crate::domain::{Role, User};
use crate::infrastructure::persistence::entity::users;

use super::error::RepositoryError;

/// User list query parameters.
#[derive(Debug, Clone, Default)]
pub struct UserListQuery {
    pub role: Option<Role>,
    pub is_active: Option<bool>,
    pub page: u64,
    pub per_page: u64,
}

/// User list result with pagination.
#[derive(Debug, Clone)]
pub struct UserListResult {
    pub users: Vec<User>,
    pub total: u64,
    pub page: u64,
    pub per_page: u64,
}

/// User repository trait.
#[async_trait]
pub trait UserRepository: Send + Sync {
    /// Finds a user by ID.
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, RepositoryError>;

    /// Finds a user by username.
    async fn find_by_username(&self, username: &str) -> Result<Option<User>, RepositoryError>;

    /// Finds all users with optional filters and pagination.
    async fn find_all(&self, query: UserListQuery) -> Result<UserListResult, RepositoryError>;

    /// Creates a new user.
    async fn create(&self, user: &User) -> Result<(), RepositoryError>;

    /// Creates a new user within a transaction.
    async fn create_in_txn(
        &self,
        txn: &DatabaseTransaction,
        user: &User,
    ) -> Result<(), RepositoryError>;

    /// Updates a user.
    async fn update(&self, user: &User) -> Result<(), RepositoryError>;

    /// Updates last login timestamp.
    async fn update_last_login(&self, user_id: Uuid) -> Result<(), RepositoryError>;

    /// Counts active admin users.
    async fn count_active_admins(&self) -> Result<u64, RepositoryError>;
}

/// User repository implementation.
pub struct UserRepositoryImpl {
    db: DatabaseConnection,
}

impl UserRepositoryImpl {
    /// Creates a new user repository.
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    fn model_to_domain(model: users::Model) -> Result<User, RepositoryError> {
        let id = Uuid::parse_str(&model.id)
            .map_err(|e| RepositoryError::DataIntegrity(format!("invalid users.id UUID: {e}")))?;
        let role: Role = model
            .role
            .parse()
            .map_err(|e: String| RepositoryError::NotFound(e))?;

        Ok(User {
            id,
            username: model.username,
            password_hash: model.password_hash,
            role,
            is_active: model.is_active,
            created_at: Utc.from_utc_datetime(&model.created_at),
            updated_at: Utc.from_utc_datetime(&model.updated_at),
            last_login_at: model.last_login_at.map(|dt| Utc.from_utc_datetime(&dt)),
            tokens_invalid_before: model
                .tokens_invalid_before
                .map(|dt| Utc.from_utc_datetime(&dt)),
        })
    }
}

#[async_trait]
impl UserRepository for UserRepositoryImpl {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, RepositoryError> {
        let model = users::Entity::find_by_id(id.to_string()).one(&self.db).await?;

        match model {
            Some(m) => Ok(Some(Self::model_to_domain(m)?)),
            None => Ok(None),
        }
    }

    async fn find_by_username(&self, username: &str) -> Result<Option<User>, RepositoryError> {
        let model = users::Entity::find()
            .filter(users::Column::Username.eq(username))
            .one(&self.db)
            .await?;

        match model {
            Some(m) => Ok(Some(Self::model_to_domain(m)?)),
            None => Ok(None),
        }
    }

    async fn find_all(&self, query: UserListQuery) -> Result<UserListResult, RepositoryError> {
        let mut select = users::Entity::find();

        // Apply filters
        if let Some(role) = &query.role {
            select = select.filter(users::Column::Role.eq(role.to_string()));
        }
        if let Some(is_active) = query.is_active {
            select = select.filter(users::Column::IsActive.eq(is_active));
        }

        // Order by created_at desc
        select = select.order_by_desc(users::Column::CreatedAt);

        // Get total count
        let total = select.clone().count(&self.db).await?;

        // Apply pagination
        let page = query.page.max(1);
        let per_page = query.per_page.clamp(1, 100);
        let offset = (page - 1) * per_page;

        let models = select
            .offset(offset)
            .limit(per_page)
            .all(&self.db)
            .await?;

        let users = models
            .into_iter()
            .map(Self::model_to_domain)
            .collect::<Result<Vec<_>, _>>()?;

        Ok(UserListResult {
            users,
            total,
            page,
            per_page,
        })
    }

    async fn create(&self, user: &User) -> Result<(), RepositoryError> {
        let active_model = users::ActiveModel {
            id: Set(user.id.to_string()),
            username: Set(user.username.clone()),
            password_hash: Set(user.password_hash.clone()),
            role: Set(user.role.to_string()),
            is_active: Set(user.is_active),
            created_at: Set(user.created_at.naive_utc()),
            updated_at: Set(user.updated_at.naive_utc()),
            last_login_at: Set(user.last_login_at.map(|dt| dt.naive_utc())),
            tokens_invalid_before: Set(user.tokens_invalid_before.map(|dt| dt.naive_utc())),
        };

        active_model.insert(&self.db).await?;
        Ok(())
    }

    async fn create_in_txn(
        &self,
        txn: &DatabaseTransaction,
        user: &User,
    ) -> Result<(), RepositoryError> {
        let active_model = users::ActiveModel {
            id: Set(user.id.to_string()),
            username: Set(user.username.clone()),
            password_hash: Set(user.password_hash.clone()),
            role: Set(user.role.to_string()),
            is_active: Set(user.is_active),
            created_at: Set(user.created_at.naive_utc()),
            updated_at: Set(user.updated_at.naive_utc()),
            last_login_at: Set(user.last_login_at.map(|dt| dt.naive_utc())),
            tokens_invalid_before: Set(user.tokens_invalid_before.map(|dt| dt.naive_utc())),
        };

        active_model.insert(txn).await?;
        Ok(())
    }

    async fn update(&self, user: &User) -> Result<(), RepositoryError> {
        let active_model = users::ActiveModel {
            id: Set(user.id.to_string()),
            username: Set(user.username.clone()),
            password_hash: Set(user.password_hash.clone()),
            role: Set(user.role.to_string()),
            is_active: Set(user.is_active),
            created_at: Set(user.created_at.naive_utc()),
            updated_at: Set(Utc::now().naive_utc()),
            last_login_at: Set(user.last_login_at.map(|dt| dt.naive_utc())),
            tokens_invalid_before: Set(user.tokens_invalid_before.map(|dt| dt.naive_utc())),
        };

        active_model.update(&self.db).await?;
        Ok(())
    }

    async fn update_last_login(&self, user_id: Uuid) -> Result<(), RepositoryError> {
        let now = Utc::now().naive_utc();

        users::Entity::update_many()
            .col_expr(users::Column::LastLoginAt, sea_orm::sea_query::Expr::value(now))
            .col_expr(users::Column::UpdatedAt, sea_orm::sea_query::Expr::value(now))
            .filter(users::Column::Id.eq(user_id.to_string()))
            .exec(&self.db)
            .await?;

        Ok(())
    }

    async fn count_active_admins(&self) -> Result<u64, RepositoryError> {
        let count = users::Entity::find()
            .filter(users::Column::Role.eq(Role::Admin.to_string()))
            .filter(users::Column::IsActive.eq(true))
            .count(&self.db)
            .await?;
        Ok(count)
    }
}
