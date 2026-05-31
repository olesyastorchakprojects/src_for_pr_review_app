use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

use crate::models::{Task, TaskFilter, TaskPriority, TaskStatus};

#[derive(Clone)]
pub struct TaskStore {
    inner: Arc<RwLock<HashMap<Uuid, Task>>>,
}

impl TaskStore {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn list(&self, filter: &TaskFilter) -> Vec<Task> {
        let store = self.inner.read().unwrap();
        let mut tasks: Vec<Task> = store
            .values()
            .filter(|task| {
                let status_match = filter
                    .status
                    .as_ref()
                    .map_or(true, |s| &task.status == s);
                let priority_match = filter
                    .priority
                    .as_ref()
                    .map_or(true, |p| &task.priority == p);
                status_match && priority_match
            })
            .cloned()
            .collect();

        tasks.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        tasks
    }

    pub fn get(&self, id: Uuid) -> Option<Task> {
        let store = self.inner.read().unwrap();
        store.get(&id).cloned()
    }

    pub fn insert(&self, task: Task) -> Task {
        let mut store = self.inner.write().unwrap();
        store.insert(task.id, task.clone());
        task
    }

    pub fn update(&self, id: Uuid, updater: impl FnOnce(&mut Task)) -> Option<Task> {
        let mut store = self.inner.write().unwrap();
        if let Some(task) = store.get_mut(&id) {
            updater(task);
            Some(task.clone())
        } else {
            None
        }
    }

    pub fn delete(&self, id: Uuid) -> bool {
        let mut store = self.inner.write().unwrap();
        store.remove(&id).is_some()
    }

    pub fn stats(&self) -> StoreStats {
        let store = self.inner.read().unwrap();
        let tasks: Vec<&Task> = store.values().collect();
        StoreStats {
            total: tasks.len(),
            pending: tasks.iter().filter(|t| t.status == TaskStatus::Pending).count(),
            in_progress: tasks.iter().filter(|t| t.status == TaskStatus::InProgress).count(),
            completed: tasks.iter().filter(|t| t.status == TaskStatus::Completed).count(),
            cancelled: tasks.iter().filter(|t| t.status == TaskStatus::Cancelled).count(),
            high_priority: tasks.iter().filter(|t| t.priority == TaskPriority::High).count(),
        }
    }
}

#[derive(serde::Serialize)]
pub struct StoreStats {
    pub total: usize,
    pub pending: usize,
    pub in_progress: usize,
    pub completed: usize,
    pub cancelled: usize,
    pub high_priority: usize,
}
