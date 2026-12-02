use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Todo;

// Request DTO for upsert todo (create when id is null, update when id is set)
#[laravel::input]
#[validate(anyone)]
pub struct UpsertTodo {
    pub id: Option<i64>,

    #[validate(required, max_length(255))]
    pub title: String,

    #[validate(max_length(1000))]
    pub description: String,

    #[validate(required)]
    pub done: bool,
}

// Response DTO for Todo item
#[derive(Serialize)]
pub struct TodoResponse {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub done: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<&Todo> for TodoResponse {
    fn from(todo: &Todo) -> Self {
        Self {
            id: todo.id,
            title: todo.title.clone(),
            description: todo.description.clone(),
            done: todo.done,
            created_at: todo.created_at,
            updated_at: todo.updated_at,
        }
    }
}
