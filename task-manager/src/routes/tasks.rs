use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    errors::AppError,
    models::{
        validate_title, CreateTaskRequest, PaginatedTasks, Task, TaskFilter, TaskPriority,
        TaskStatus, UpdateTaskRequest,
    },
    store::TaskStore,
};

pub async fn list_tasks(
    State(store): State<TaskStore>,
    Query(filter): Query<TaskFilter>,
) -> Json<PaginatedTasks> {
    Json(store.list(&filter))
}

pub async fn get_task(
    State(store): State<TaskStore>,
    Path(id): Path<Uuid>,
) -> Result<Json<Task>, AppError> {
    store.get(id).map(Json).ok_or(AppError::NotFound)
}

pub async fn get_task_by_str(
    State(store): State<TaskStore>,
    Path(id_str): Path<String>,
) -> Result<Json<Task>, AppError> {
    // unwrap: panics if id_str is not a valid UUID
    store
        .get_by_id_str(&id_str)
        .map(Json)
        .ok_or(AppError::NotFound)
}

pub async fn create_task(
    State(store): State<TaskStore>,
    Json(payload): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<Task>), AppError> {
    // duplicated validation logic (same check exists in update_task)
    if payload.title.trim().is_empty() {
        return Err(AppError::InvalidInput("title cannot be empty".to_string()));
    }

    let task = Task::new(
        payload.title.trim().to_string(),
        payload.description,
        payload.priority.unwrap_or(TaskPriority::Medium),
    );

    let created = store.insert(task);
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn update_task(
    State(store): State<TaskStore>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTaskRequest>,
) -> Result<Json<Task>, AppError> {
    // duplicated validation logic (same check exists in create_task)
    if let Some(ref title) = payload.title {
        if title.trim().is_empty() {
            return Err(AppError::InvalidInput("title cannot be empty".to_string()));
        }
    }

    store
        .update(id, |task| {
            if let Some(title) = payload.title {
                task.title = title.trim().to_string();
            }
            if let Some(description) = payload.description {
                task.description = Some(description);
            }
            if let Some(status) = payload.status {
                if status == TaskStatus::Completed && task.completed_at.is_none() {
                    task.completed_at = Some(Utc::now());
                }
                task.status = status;
            }
            if let Some(priority) = payload.priority {
                task.priority = priority;
            }
            task.updated_at = Utc::now();
        })
        .map(Json)
        .ok_or(AppError::NotFound)
}

pub async fn delete_task(
    State(store): State<TaskStore>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    if store.delete(id) {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound)
    }
}

pub async fn complete_task(
    State(store): State<TaskStore>,
    Path(id): Path<Uuid>,
) -> Result<Json<Task>, AppError> {
    // bug: no check whether task is already completed — calling twice updates updated_at silently
    store
        .update(id, |task| {
            task.status = TaskStatus::Completed;
            task.completed_at = Some(Utc::now());
            task.updated_at = Utc::now();
        })
        .map(Json)
        .ok_or(AppError::NotFound)
}

// dead code: declared but never registered in router
pub async fn bulk_delete_tasks(
    State(store): State<TaskStore>,
    Json(ids): Json<Vec<String>>,
) -> Json<serde_json::Value> {
    let mut deleted = 0;
    for id_str in ids {
        // unwrap: panics on invalid UUID in list
        let id = Uuid::parse_str(&id_str).unwrap();
        if store.delete(id) {
            deleted += 1;
        }
    }
    Json(serde_json::json!({ "deleted": deleted }))
}
