use laravel::db::Transaction;

// The `users` table of a CSGT app: what `laravel new` creates, plus the `active` flag cancerbero adds.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            table.boolean("active").default(true);
            table.timestamps();
        })
        .await
}
