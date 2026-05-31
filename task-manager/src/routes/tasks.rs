use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    errors::AppError,
    models::{CreateTaskRequest, Task, TaskFilter, TaskPriority, TaskStatus, UpdateTaskRequest},
    store::TaskStore,
};

pub async fn list_tasks(
    State(store): State<TaskStore>,
    Query(filter): Query<TaskFilter>,
) -> Json<Vec<Task>> {
    Json(store.list(&filter))
}

pub async fn get_task(
    State(store): State<TaskStore>,
    Path(id): Path<Uuid>,
) -> Result<Json<Task>, AppError> {
    store.get(id).map(Json).ok_or(AppError::NotFound)
}

pub async fn create_task(
    State(store): State<TaskStore>,
    Json(payload): Json<CreateTaskRequest>,
) -> Result<(StatusCode, Json<Task>), AppError> {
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
    store
        .update(id, |task| {
            task.status = TaskStatus::Completed;
            task.completed_at = Some(Utc::now());
            task.updated_at = Utc::now();
        })
        .map(Json)
        .ok_or(AppError::NotFound)
}
