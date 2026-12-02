use laravel::hash::Password;
use laravel::time::Timestamp;
use laravel::validation::Sometimes;
use serde::Serialize;

use crate::models::User;

/// Request DTO for user registration.
#[laravel::input]
#[validate(anyone)]
pub struct RegisterRequest {
    #[validate(required, max_length(255))]
    pub name: String,

    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    pub email: String,

    #[validate(required, password, confirmed)]
    pub password: Password,
}

/// Request DTO for user login.
#[laravel::input]
#[validate(anyone)]
pub struct LoginRequest {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,

    #[validate(required)]
    pub password: Password,
}

/// Request DTO for updating the authenticated user's profile.
#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfileRequest {
    #[validate(required, max_length(255))]
    pub name: Sometimes<String>,

    #[validate(required, email, unique(User::email, ignore = user))]
    #[transform(lowercase)]
    pub email: Sometimes<String>,
}

/// Response DTO for the authenticated user's profile.
/// Excludes `password` and `remember_token` so they never leak over JSON.
#[derive(Serialize)]
pub struct ProfileResponse {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<&User> for ProfileResponse {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified_at: user.email_verified_at,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}
