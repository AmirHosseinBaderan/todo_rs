use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::dtos::auth::ProfileResponse;
use crate::models::User;

pub async fn show(Authenticated(user): Authenticated<User>) -> Json<ProfileResponse> {
    Json(ProfileResponse::from(&user))
}
