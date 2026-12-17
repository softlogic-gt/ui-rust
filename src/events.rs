use laravel::event::Event;

/// Dispatched by `POST /register` after the user row is inserted and before they are logged in, inside the
/// transaction that inserts it. See `docs/decisions/0005-registered-event.md`.
#[derive(Event)]
#[event(at_dispatch)]
pub struct Registered {
    /// The new user's `users.id`.
    pub user_id: u64,
    /// The new user's email.
    pub email: String,
}
