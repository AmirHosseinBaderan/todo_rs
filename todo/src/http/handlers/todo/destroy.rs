use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Todo, User};

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<serde_json::Value>> {
    let todo = Todo::find_or_fail(id).await?;

    // Ensure the todo belongs to the authenticated user.
    if todo.user_id != user.id {
        return Err(laravel::abort(404));
    }

    todo.delete().await?;

    Ok(Json(json!({
        "message": "Todo deleted",
    })))
}
