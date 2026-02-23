//! HTTP request handlers.

mod admin;
mod auth;
mod compensate;
mod dashboard;
mod decrease;
mod idempotency;
mod import;
mod ledger;
mod query;
mod settings;
mod user;

pub use admin::{
    handle_create_adjustment, handle_get_history, handle_get_inventory_detail,
    handle_list_inventory,
};
pub use auth::{handle_login, handle_logout, handle_refresh};
pub use compensate::handle_compensate;
pub use dashboard::{handle_dashboard_alerts, handle_dashboard_chart, handle_dashboard_summary};
pub use decrease::handle_decrease;
pub use idempotency::{handle_get_idempotency, handle_list_idempotency};
pub use import::{handle_import_execute, handle_import_preview};
pub use ledger::{handle_export_ledger, handle_list_ledger};
pub use query::handle_get_inventory;
pub use settings::{handle_get_settings, handle_update_settings};
pub use user::{
    handle_change_password, handle_create_user, handle_get_me, handle_list_users,
    handle_reset_user_password, handle_update_user,
};
