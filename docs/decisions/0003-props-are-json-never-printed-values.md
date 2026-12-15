# 0003. The screens' props are one JSON attribute

- Status: accepted
- Date: 2026-12-15

## Context

`csgt-utils/app-template` ADR 0001: the app's MiniJinja formatter puts a zero-width space between the braces of every printed value so Vue does not interpolate `{{ ... }}` in user data. A value printed into a form field then changes when it is submitted. `tasks/carry-over.md` asks this package to keep `old`/`errors` as props and to test that `old()` input with `{{` comes back unchanged.

PHP's `component.blade.php` printed each prop as a separate attribute, with `json_encode` inside double quotes for objects.

## Decision

`resources/views/component.html` prints one attribute, `v-bind='{{ props|tojson }}'`, in single quotes (`templates.md`: never `tojson` in double quotes). `tojson` is marked safe, so the formatter leaves it alone, and it escapes `<`, `>`, `&` and `'`. Vue binds the object's keys to the component's props (`forgot-url` and the others keep PHP's kebab-case names). Nothing user-supplied is ever printed as text or as a plain attribute.

## Consequences

- `old.email` with `{{ ... }}` reaches `<csgt-login>` byte for byte (`tests/login.rs`, `tests/settings.rs`).
- The sidebar components read `old` in `data()`, so the text lands in an `<input>` value through Vue, not through the HTML.
- A layout that prints `props` any other way loses the guarantee; the view is the only place that does it.
