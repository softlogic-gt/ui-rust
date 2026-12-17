use laravel::auth::Authenticatable;
use laravel::db;
use serde_json::Value;

/// Whether `users.active` is set for the user. The carry-over from csgt-cancerbero: its `god::is_active` reads the same column.
///
/// # Errors
///
/// Fails when the database can't be queried.
pub async fn is_active<U: Authenticatable>(user: &U) -> laravel::Result<bool> {
    let id = match serde_json::to_value(user.auth_id())? {
        Value::String(id) => id,
        id => id.to_string(),
    };
    let row = db::query!("SELECT active FROM users WHERE id = {id}")
        .select_one()
        .await?;

    row.map_or(Ok(false), |row| row.try_get("active"))
}
