# Test fixtures

Small, static inputs that cannot be generated at test time (for example sample
`config/*.toml` variants or captured `docker system df --format json` output).

Rules:

- Prefer generating filesystem trees at test time with `tempfile` (helpers in
  `tests/support/`). Do not commit large or binary fixtures.
- Fixtures must contain no real user data, usernames, or machine-specific paths.
