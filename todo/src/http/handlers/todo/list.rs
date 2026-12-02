use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::json;

use crate::http::dtos::todo::TodoResponse;
use crate::models::{Todo, User};

pub async fn get_list(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let todos = Todo::query()
        .filter(Todo::user_id.eq(user.id))
        .with(Todo::user)
        .get()
        .await?;

    Ok(Json(json!({
        "todos": todos.iter().map(TodoResponse::from).collect::<Vec<_>>(),
    })))
}
