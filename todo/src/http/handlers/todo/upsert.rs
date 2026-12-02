use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::http::dtos::todo::{TodoResponse, UpsertTodo};
use crate::models::{Todo, User};

pub async fn upsert(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UpsertTodo>,
) -> laravel::Result<Json<serde_json::Value>> {
    match form.id {
        None => {
            let todo = create!(Todo {
                user: &user,
                title: &form.title,
                description: &form.description,
                done: form.done,
            })
            .await?;

            Ok(Json(json!({
                "message": "Todo created",
                "todo": TodoResponse::from(&todo),
            })))
        }
        Some(id) => {
            let mut todo = Todo::find_or_fail(id).await?;

            // Ensure the todo belongs to the authenticated user.
            if todo.user_id != user.id {
                return Err(laravel::abort(404));
            }

            update!(todo {
                title: form.title,
                description: form.description,
                done: form.done,
            })
            .await?;

            Ok(Json(json!({
                "message": "Todo updated",
                "todo": TodoResponse::from(&todo),
            })))
        }
    }
}
