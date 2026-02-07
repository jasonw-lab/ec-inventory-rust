//! Data Transfer Objects for API requests and responses.

mod request;
mod response;

pub use request::{CompensateRequest, DecreaseRequest};
pub use response::{CompensateResponse, DecreaseResponse, ErrorResponse, InventoryResponse};
