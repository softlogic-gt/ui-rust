use laravel::db::Transaction;

// What an app's default-role hook writes to: a role per user.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_roles", |table| {
            table.id();
            table.big_integer("user_id");
            table.string("role");
        })
        .await
}
