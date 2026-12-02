use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("todos", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
        })
        .await
}
