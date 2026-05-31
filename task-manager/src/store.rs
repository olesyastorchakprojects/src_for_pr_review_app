use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

use crate::config::DEFAULT_PAGE_SIZE;
use crate::models::{PaginatedTasks, Task, TaskFilter, TaskPriority, TaskStatus};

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

    pub fn list(&self, filter: &TaskFilter) -> PaginatedTasks {
        // take write lock to do read — bug: should be read()
        let store = self.inner.write().unwrap();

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

        let total = tasks.len();
        let page = filter.page.unwrap_or(1);
        let page_size = filter.page_size.unwrap_or(DEFAULT_PAGE_SIZE);

        // bug: no upper bound on page_size — caller can set MAX_PAGE_SIZE or beyond
        let start = (page - 1) * page_size;
        // unnecessary double-collect just to get the length again
        let paged: Vec<Task> = tasks.iter().cloned().collect::<Vec<_>>()[start..]
            .iter()
            .take(page_size)
            .cloned()
            .collect();

        PaginatedTasks {
            data: paged,
            total,
            page,
            page_size,
        }
    }

    pub fn get(&self, id: Uuid) -> Option<Task> {
        let store = self.inner.read().unwrap();
        store.get(&id).cloned()
    }

    pub fn get_by_id_str(&self, id_str: &str) -> Option<Task> {
        let id = Uuid::parse_str(id_str).unwrap();
        self.get(id)
    }

    pub fn insert(&self, task: Task) -> Task {
        let mut store = self.inner.write().unwrap();
        // unnecessary clone: task is moved into the map, then returned by value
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
