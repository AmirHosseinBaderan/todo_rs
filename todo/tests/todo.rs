use app::models::{Todo, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn authenticated_user_can_list_todos(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/todos").acting_as(&user).await.assert_ok().assert_json(json!({
        "todos": [],
    }));

    Ok(())
}

#[laravel::test]
async fn authenticated_user_can_create_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/todos")
        .acting_as(&user)
        .json(json!({
            "title": "Buy groceries",
            "description": "Milk, eggs, bread",
            "done": false,
        }))
        .await;

    response.assert_ok().assert_json(json!({
        "message": "Todo created",
        "todo": {
            "title": "Buy groceries",
            "description": "Milk, eggs, bread",
            "done": false,
        },
    }));

    // Verify the todo was saved and belongs to the user.
    let todo = Todo::query()
        .filter(Todo::user_id.eq(user.id))
        .first()
        .await?
        .expect("todo should exist");

    assert_eq!(todo.title, "Buy groceries");
    assert_eq!(todo.user_id, user.id);

    Ok(())
}

#[laravel::test]
async fn authenticated_user_can_update_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let todo = create!(Todo {
        user: &user,
        title: "Original title",
        description: "Original description",
        done: false,
    })
    .await?;

    app.post("/todos")
        .acting_as(&user)
        .json(json!({
            "id": todo.id,
            "title": "Updated title",
            "description": "Updated description",
            "done": true,
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "message": "Todo updated",
            "todo": {
                "title": "Updated title",
                "description": "Updated description",
                "done": true,
            },
        }));

    Ok(())
}

#[laravel::test]
async fn authenticated_user_can_delete_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let todo = create!(Todo {
        user: &user,
        title: "To be deleted",
        description: "Temporary",
        done: false,
    })
    .await?;

    app.delete(format!("/todos/{}", todo.id).as_str())
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "message": "Todo deleted",
        }));

    Ok(())
}

#[laravel::test]
async fn guest_cannot_access_todos(app: Application) {
    app.get("/todos").await.assert_guest();
}
