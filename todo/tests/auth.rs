use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .json(json!({
            "name": "Amir",
            "email": "amir@example.com",
            "password": "password",
            "password_confirmation": "password",
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "message": "Registered successfully",
            "user": {
                "name": "Amir",
                "email": "amir@example.com",
            },
        }));

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/login")
        .json(json!({
            "email": user.email,
            "password": "password",
        }))
        .await;

    response.assert_ok().assert_authenticated_as(&user);

    app.get("/profile").with_cookies_from(&response).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn authenticated_user_can_get_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "id": user.id,
            "name": user.name,
            "email": user.email,
        }));

    Ok(())
}

#[laravel::test]
async fn authenticated_user_can_update_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/profile")
        .acting_as(&user)
        .json(json!({
            "name": "Amir Updated",
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "name": "Amir Updated",
            "email": user.email,
        }));

    Ok(())
}
