# 0002. A user with `users.active = false` gets the wrong-password response

- Status: accepted
- Date: 2026-12-15

## Context

`tasks/carry-over.md` (from csgt-cancerbero, its ADR 0007): `CSGT_GOD_ENABLED=false` shuts the god user out only because login rejects inactive users, and `ui` never checked `users.active`. The rejection must not reveal the account: it has to be indistinguishable from a wrong password.

`csgt_cancerbero::god::is_active` already reads `SELECT active FROM users WHERE id = ?`. Depending on csgt-cancerbero for one query would tie every app that wants only the auth screens to the ACL package (and its migrations), and the plan says `csgt-auth` does not depend on it.

## Decision

- After `Auth::validate` returns a user (so the password was right), `login` runs the same query (`src/active.rs`). A false or missing row counts as a failed login: it hits the rate limiter, and answers with the same error on `email` ("credentials do not match") and the same status as a wrong password. A browser gets the same redirect back with the same `errors` and `old` props; a JSON client gets the same `422`. A test compares the two screens.
- `Auth::validate` already spends the same bcrypt time for a missing user, a wrong password and a right one, so the extra query is only on the path where the password matched.
- The password reset, which logs the user in after `Passwords::reset`, applies the same check: an inactive user gets the new password stored but is sent to the login screen, not signed in. A reset must not be a way around the rule.
- `AUTH_REQUIRE_ACTIVE=false` turns the check off, for an app whose `users` table has no `active` column. With the check on and no column, login fails with a server error: a missing column must not silently let everyone in.
- Not done: filtering inactive users in the guard's `UserProvider::find`, which would also end the sessions that are already open when someone is deactivated. The provider is the application's (`model::Users<User>`); a package cannot register guards. An app that wants it implements `UserProvider` with the filter.

## Consequences

- An app that deactivates a user (or sets `CSGT_GOD_ENABLED=false`) stops new logins, not sessions already open.
- The package assumes `users(id, active)`. The table name is not configurable, as in csgt-cancerbero.
