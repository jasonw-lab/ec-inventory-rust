//! HTTP request handlers.

mod compensate;
mod decrease;
mod query;

pub use compensate::handle_compensate;
pub use decrease::handle_decrease;
pub use query::handle_get_inventory;
