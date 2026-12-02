use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::dtos::auth::{ProfileResponse, UpdateProfileRequest};
use crate::models::User;

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfileRequest>,
) -> laravel::Result<Json<ProfileResponse>> {
    update!(user { ..input }).await?;

    Ok(Json(ProfileResponse::from(&user)))
}
