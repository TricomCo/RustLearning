//! ch29 综合实战：进销存 REST API 分层实现
//! lib.rs 仅做模块聚合（main 薄、逻辑在模块）

pub mod auth;
pub mod db;
pub mod models;
pub mod store;