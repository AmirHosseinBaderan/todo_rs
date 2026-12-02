use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::http::dtos::auth::{ProfileResponse, RegisterRequest};
use crate::models::User;

pub async fn register(
    auth: Auth<User>,
    Valid(form): Valid<RegisterRequest>,
) -> laravel::Result<Json<serde_json::Value>> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Json(json!({
        "message": "Registered successfully",
        "user": ProfileResponse::from(&user),
    })))
}
