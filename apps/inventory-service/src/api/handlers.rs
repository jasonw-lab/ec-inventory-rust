//! HTTP request handlers.

mod admin;
mod compensate;
mod decrease;
mod query;

pub use admin::{
    handle_create_adjustment, handle_get_history, handle_get_inventory_detail,
    handle_list_inventory,
};
pub use compensate::handle_compensate;
pub use decrease::handle_decrease;
pub use query::handle_get_inventory;
