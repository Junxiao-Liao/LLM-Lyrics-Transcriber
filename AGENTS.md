# Project rules

## Code

- **Files:** organize by feature.
- **Style:** elegant functional programming: higher-order functions, pure boundaries, the type system, and so on. Parallel work communicates by message passing.
- **Reuse:** keep files and functions minimal and orthogonal, so they are easy to reuse and repeat little. Prefer no macros unless necessary.
- **Names:** trivial and self-explanatory. Say what the thing is in plain words, with no invented one-word terms. Always be explicit, even if the name is long.
- **Comments:** none in code.

## Database

- Follow third normal form or higher.
- Use the database only to store and fetch data. Do all computation in programming languages.

## Tests and CI

- No unit tests.
- Always have end-to-end tests in CI.

## Docs

- The only docs are `README.md`, `AGENTS.md` and the `docs/` folder.
- `README.md` is for humans: short enough, with only necessary information.

## Branches and releases

- `main` is the working branch. Never work directly on a release branch.
- Always create release branches from `main`, and start their names with `release/`. What follows `release/` is the release name.

## Commits

- Always describe the change in detail.
- Never add agent attribution.
