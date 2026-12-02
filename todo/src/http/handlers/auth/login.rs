use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::json;

use crate::http::dtos::auth::{LoginRequest, ProfileResponse};
use crate::models::User;

pub async fn login(auth: Auth<User>, Valid(form): Valid<LoginRequest>) -> laravel::Result<Json<serde_json::Value>> {
    let user = auth.attempt(&form.email, &form.password).await?;

    Ok(Json(json!({
        "message": "Logged in successfully",
        "user": ProfileResponse::from(&user),
    })))
}
