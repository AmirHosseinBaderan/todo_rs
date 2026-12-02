# Todo — Laravel for Rust

A JSON API built with [Laravel for Rust](https://laravel.com/rust). Provides user authentication (register, login, profile) and user-owned todo items (list, upsert, delete).

## How this project works

The app is a stateless JSON API. All routes live under the `web` middleware group (session-based auth) and are split by domain:

- **Auth** — `POST /register`, `POST /login`, `GET /profile`, `PUT /profile`
- **Todos** — `GET /todos`, `POST /todos`, `DELETE /todos/{id}`
- **Meta** — `GET /api/version`, `GET /up`

Request flow:

1. `src/app.rs` registers the session guard (`model::Users<User>`), routes, and middleware.
2. `src/routes/web.rs` maps URIs to handlers, wrapping protected routes in `Authenticate` middleware.
3. `src/http/handlers/` contain the request logic. Each handler receives validated DTOs (`Valid<T>`) and/or authenticated models (`Authenticated<User>`).
4. `src/http/dtos/` define request/response shapes with validation rules (`#[laravel::input]`, `#[validate(...)]`).
5. `src/models/` define database tables (`#[model]`) and relationships (`#[belongs_to]`, `#[has_many]`).
6. `database/migrations/` evolve the schema forward-only.

Session cookies carry auth state, so API clients (or `api.http`) must send cookies between requests — login first, then hit protected endpoints.

## How to add routes

Edit `src/routes/web.rs` (or `api.rs` for the `/api`-prefixed group). Each route file receives a `Router`:

```rust
use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::todo::{list, upsert, destroy};

pub fn routes(route: &mut Router) {
    route
        .middleware(Authenticate)
        .group(|route| {
            route.get("/todos", list::get_list);
            route.post("/todos", upsert::upsert);
            route.delete("/todos/{id}", destroy::destroy);
        });

    route.fallback(async || laravel::abort(404));
}
```

Register the route file in `src/app.rs`:

```rust
.with_routing(|routing, _| {
    routing.web(routes::web::routes);
})
```

Routes in `src/routes/api.rs` are automatically prefixed with `/api`.

## How to add models

Create a struct under `src/models/`, annotate with `#[model]`, map each field to a column, then register it in `src/models/mod.rs`.

Example — `src/models/todo.rs`:

```rust
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Todo {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub description: String,
    pub done: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}
```

Register in `src/models/mod.rs`:

```rust
mod todo;
mod user;

pub use todo::Todo;
pub use user::{User, UserFactory};
```

Then create a migration (see below) for the table.

## Relationships between tables

Laravel for Rust declares relationships as non-column fields annotated with `#[belongs_to]` / `#[has_many]` / etc.:

**Child belongs to parent** — `Todo` belongs to `User` (`user_id` foreign key):

```rust
#[belongs_to]
pub user: BelongsTo<User>,
```

**Parent has many children** — `User` has many `Todo`:

```rust
#[has_many]
pub todos: HasMany<Todo>,
```

By convention the foreign key is the parent's snake-case name plus `_id` (`user_id` for `User`). Override with `foreign_key` / `local_key` if needed.

Eager-load when querying:

```rust
Todo::query()
    .filter(Todo::user_id.eq(user.id))
    .with(Todo::user)
    .get()
    .await?;
```

## Migrations

Each migration is a file under `database/migrations/` exporting an `async fn migrate(tx: &mut AnyTransaction<'_>)`. Migrations run forward-only.

Create a new table:

```rust
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("todos", |table| {
            table.id();
            table.string("title");
            table.text("description");
            table.boolean("done");
            table.timestamps();
        })
        .await
}
```

Alter an existing table:

```rust
tx.schema()
    .alter("todos", |table| {
        table.foreign_id("user_id").constrained().cascade_on_delete();
    })
    .await
```

Run migrations:

```bash
laravel migrate
# or
cargo run -- migrate
```

## Middleware

Middleware implements `laravel::http::Middleware` or uses the `#[middleware]` attribute on an async fn:

```rust
use laravel::http::{Next, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
```

Register middleware per group in `src/app.rs`:

```rust
.with_middleware(|middleware, _| {
    middleware.web(|web| {
        web.append(example_middleware);
    });
})
```

Or attach to specific routes:

```rust
route.middleware(Authenticate).group(|route| { ... });
route.without_middleware::<PreventRequestForgery>().group(|route| { ... });
```

## Commands

- `cargo test` — run the test suite
- `cargo test <name>` — run tests matching a name
- `cargo clippy --all-targets` — lint
- `cargo fmt` — format
- `laravel route:list` — list registered routes
- `laravel migrate` — run migrations
- `cargo run -- <command>` — run any `laravel` CLI command without the CLI installed

## Testing

Tests live in `tests/` and use `#[laravel::test]`. Example:

```rust
use app::models::{Todo, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn authenticated_user_can_create_todo(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/todos")
        .acting_as(&user)
        .json(json!({ "title": "Buy groceries", "done": false }))
        .await
        .assert_ok();

    Ok(())
}
```

## API request file

`api.http` contains ready-to-run request examples for VS Code REST Client / IntelliJ HTTP Client:

```
POST {{baseUrl}}/register
GET    {{baseUrl}}/profile
POST   {{baseUrl}}/todos
DELETE {{baseUrl}}/todos/1
```

Auth cookies persist across requests in the client, so log in before calling protected endpoints.
