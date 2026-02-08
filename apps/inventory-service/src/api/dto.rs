//! Data Transfer Objects for API requests and responses.

mod request;
mod response;

// Public API DTOs
pub use request::{CompensateRequest, DecreaseRequest};
pub use response::{CompensateResponse, DecreaseResponse, ErrorResponse, InventoryResponse};

// Admin API DTOs
pub use request::{
    AdjustmentRequest, AdjustmentType, HistoryQuery, InventoryListQuery, InventorySortOrder,
    StockStatus,
};
pub use response::{
    AdjustmentResponse, HistoryEntry, HistoryListResponse, InventoryDetailResponse,
    InventoryListItem, InventoryListResponse, PaginationInfo,
};
