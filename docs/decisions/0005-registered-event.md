# 0005. Registration dispatches a `Registered` event inside the insert's transaction

- Status: accepted
- Date: 2026-12-17

## Context

`POST /register` inserts the user with raw SQL (the package does not know the app's model) and fired nothing, so an app could not give new users a default role. barbershop-rust hit this. A role that is assigned after the response, or not at all, leaves a user who can log in and has no permissions.

`laravel-rust` 0.3 has events (`events.md`): `dispatch` waits for the commit when called in a transaction, unless the listener or the event is `at_dispatch`, in which case it runs immediately, inside the transaction, and a listener error rolls it back.

## Decision

- The package defines `csgt_auth::Registered { user_id: u64, email: String }`, marked `#[event(at_dispatch)]`.
- Both register handlers wrap the `INSERT` and `Registered { .. }.dispatch()` in one `db::transaction`. The user is logged in (and, with verification, mailed) after the commit.
- The app listens with `#[listener]` in its `app` crate (or `events.listen` in `with_events`). Every listener of this event runs inside the transaction, so a listener that returns `Err` rolls the user back and the request fails with the error (500, JSON or HTML). A listener that must not block registration reports its error and returns `Ok`.
- No trait or container binding: the framework's events already do the job, and several listeners (role, audit, welcome data) can coexist.

## Consequences

- Apps without listeners see no change besides the transaction.
- Listeners must be quick and must not send mail or call remote services: they hold the transaction open, and a rollback cannot undo a sent message. Use a queued job or a regular listener on another event for that.
- The transaction does not cover the session login or the verification email.
