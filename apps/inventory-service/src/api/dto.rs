//! Data Transfer Objects for API requests and responses.

mod auth;
mod request;
mod response;

// Public API DTOs
pub use request::{CompensateRequest, DecreaseRequest};
pub use response::{CompensateResponse, DecreaseResponse, ErrorResponse, InventoryResponse};

// Auth API DTOs
pub use auth::{
    ChangePasswordRequest, ChangePasswordResponse, CreateUserRequest, CreateUserResponse,
    LoginRequest, LoginResponse, RefreshRequest, RefreshResponse, ResetUserPasswordRequest,
    ResetUserPasswordResponse, UpdateUserRequest, UpdateUserResponse, UserListItem, UserListQuery,
    UserListResponse, UserPagination, UserProfileResponse, parse_create_role, parse_mutable_role,
};

// Admin API DTOs
pub use request::{
    AdjustmentRequest, AdjustmentType, HistoryQuery, InventoryListQuery, InventorySortOrder,
    StockStatus,
};
pub use response::{
    AdjustmentResponse, HistoryEntry, HistoryListResponse, InventoryDetailResponse,
    InventoryListItem, InventoryListResponse, PaginationInfo,
};

// ISSUE-007: Dashboard API DTOs
pub use response::{
    AlertItem, ChartDataPoint, DashboardAlertsResponse, DashboardChartResponse,
    DashboardSummaryResponse,
};

// ISSUE-009: Ledger API DTOs
pub use request::LedgerListQuery;
pub use response::{LedgerEntry, LedgerListResponse};

// ISSUE-010: Idempotency Records API DTOs
pub use request::IdempotencyListQuery;
pub use response::{IdempotencyListResponse, IdempotencyRecordDto};

// ISSUE-011: Import API DTOs
pub use request::{ImportExecuteRequest, ImportType};
pub use response::{
    ImportError, ImportExecuteResponse, ImportPreviewResponse, ImportPreviewRow, ImportStats,
};

// ISSUE-012: Settings API DTOs
pub use request::UpdateSettingsRequest;
pub use response::SettingsResponse;
