use axum::{extract::State, Json};
use serde_json::{json, Value};

use crate::store::TaskStore;

pub async fn health_check() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "task-manager",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

pub async fn stats(State(store): State<TaskStore>) -> Json<Value> {
    let stats = store.stats();
    Json(json!({
        "status": "ok",
        "stats": stats,
    }))
}
