# Agent guidance

## Scope and architecture

- Use `README.md` for the project summary, architecture, and environment setup.
  Check handlers, shared request types, tests, and examples for API behaviour.
- This crate queries the Home Power Monitor database and exposes a read-only
  monitor relay. Schema migrations belong to the upstream `home_power_monitor`
  repository under `src/migrations/`; do not invent a separate analytics schema.
- Database configuration and row models live in `src/database/types/`.
  HTTP configuration, requests, and response types live in `src/http/types/`.
- Register REST paths and handlers in `src/http/endpoints.rs`, MCP tools in
  `src/http/mcp/endpoints.rs`, and compose the routers in `src/http.rs`.
- MCP tools dispatch to REST handlers in-process. Keep validation and input
  schemas derived from the shared request structs rather than duplicating logic.
- Preserve existing public re-exports and the original strict
  `/devices/{id}/energy` response and incomplete-data error contract.
- For public API changes, update relevant runnable `examples/`, tests, and README
  documentation together. Keep stable error codes and the shared JSON envelope.

## Analytics invariants

- Requested periods are half-open: start included, end excluded. Calendar
  endpoints and standing-charge days use UTC, not the host's local timezone.
- Stored energy is in Wh; kWh requires division by 1000. Power is in W.
  A sample-average power value is not a time-weighted average.
- Preserve null/missing values and coverage metadata. New energy analytics may
  return estimates with `complete=false`; do not silently turn missing data into
  zero or incomplete totals into complete measurements.
- Preserve proportional energy allocation at sample boundaries and detection of
  excessive gaps, overlapping samples, and invalid sample intervals.
- Cost rates are caller-supplied nonnegative decimal values in GBP (strings for
  MCP). Standing charge applies once per UTC day touched by the requested period.
  Preserve decimal arithmetic and the documented rounding of separate charges.
- Live monitor values and stored device analytics have different provenance.
  Preserve the relay's GET-only routes, fixed configured upstream, timeout,
  response-size limit, and redirect policy. Keep live cost configuration distinct
  from caller-supplied analytics tariffs.

## Development and verification

- CI, Docker, and Nix currently use Rust 1.97.1. The active Cargo configuration
  is `.cargo/config.toml`; use the existing lockfile and toolchain conventions.
- Use `.agents/skills/analytics-verification/SKILL.md` when changing Rust, SQL,
  dependencies, or build/test configuration, or when asked to verify the repo.
- The standard database-free checks, matching Continuous Build, are:

  ```sh
  cargo fmt --check
  SQLX_OFFLINE=true cargo build --locked --all-targets --all-features
  SQLX_OFFLINE=true cargo clippy --locked --all-targets --all-features -- -D warnings
  SQLX_OFFLINE=true cargo test --locked --all-targets --all-features
  ```

- For SQL, database mapping, or analytics changes, also run the ignored
  PostgreSQL fixtures using the test-database setup in `README.md`. Standard
  Cargo tests skip them; offline compilation does not validate runtime SQL queries.
- `.sqlx/` holds metadata for SQLx query macros. Refresh it against a compatible
  development schema when those macro queries or mapped schema change. The
  fixtures supply temporary test tables, not the full schema.
- Use existing MegaLinter skills for repository lint tasks. Keep fixes scoped;
  do not weaken checks to obtain a passing result.
- For Docker, Cross, or Nix changes, run the relevant build/check workflow in
  addition to Rust checks. Distinguish compilation from deployment or Pi testing.
- Report checks actually run, failures, and skipped checks with their reasons.
  Documentation-only changes need relevant document/link checks, not Rust rebuilds.

## Working agreements

- Preserve unrelated working-tree changes. Use separate conventional commits for
  logical changes; use `feat!` for breaking external API changes.
- Keep local credentials and environment values out of logs and generated docs.
  Use disposable databases for fixture verification; never reset a live database.
- A coding task does not authorize deployment, device control, or changes to the
  sibling monitor repository. Follow the user's explicitly requested scope.
