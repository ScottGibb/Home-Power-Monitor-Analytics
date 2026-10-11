---
name: analytics-verification
description: Verify Home Power Monitor Analytics changes to Rust, SQL, dependencies, or build/test configuration using CI-aligned checks and disposable PostgreSQL fixtures. Use when implementing those changes or asked to verify the repo.
---

# Analytics verification

Run from the analytics repository root. Read `AGENTS.md` and inspect the diff to
choose the relevant checks. `.github/workflows/continuous-build.yaml` is the
source for Rust CI commands and toolchain; inspect it if these instructions drift.

## Rust and dependency changes

Use the existing lockfile and run:

```sh
cargo fmt --check
SQLX_OFFLINE=true cargo build --locked --all-targets --all-features
SQLX_OFFLINE=true cargo clippy --locked --all-targets --all-features -- -D warnings
SQLX_OFFLINE=true cargo test --locked --all-targets --all-features
```

These commands compile the examples and run database-free unit, HTTP, relay, and
MCP tests. The relay tests start local mock listeners; a sandbox socket denial is
an environment limitation to resolve or report, not an application regression.

## SQL, database mappings, and analytics changes

Start a disposable PostgreSQL 17 instance using the
[README setup](../../../README.md#disposable-postgresql-fixture-tests), then run
from the repository root with explicit test connection settings:

```sh
DATABASE_IP_ADDRESS=127.0.0.1 DATABASE_PORT=55432 \
DATABASE_NAME=analytics_test DATABASE_USERNAME=postgres DATABASE_PASSWORD=postgres \
SQLX_OFFLINE=true cargo test --locked --lib --all-features -- --ignored
```

Adjust the port to match the test instance. Stop the container after testing,
including after a failure. Do not run against the local `.env` database.
Standard Cargo tests skip the ignored coverage/gaps and energy fixtures.
Runtime `query_as` SQL is not checked by offline compilation.

- For SQLx macro query changes, refresh affected `.sqlx/` metadata against a
  compatible development schema using `SQLX_OFFLINE=false cargo sqlx prepare`.
  Schema migrations belong to the upstream monitor repo's `src/migrations/`.
  The fixtures' temporary tables do not supply that full schema.
- Extend relevant fixtures when behaviour changes. Cover affected boundaries,
  missing readings, duplicates, gaps, overlaps, partial buckets, and completeness
  rather than adding tests that merely mirror the implementation.
- For cost changes, check UTC days touched, midnight exclusion, missing energy,
  separate decimal charges, and rounding in `src/http/tests/cost.rs`.

## API, MCP, relay, and build changes

- For request or route changes, retain shared REST/MCP validation and schemas.
  Run the MCP tests, including `every_mcp_tool_has_a_registered_rest_get_route`,
  as part of the standard suite. That route test proves registration, not that
  every tool succeeds against real data; add relevant behavioural coverage.
- For relay changes, retain the local mock tests for upstream errors, timeout,
  response limits, URL validation, and unconfigured operation.
- For Docker or Cross changes, verify the affected ARM64/ARMv7 build using the
  existing README commands and workflow configuration. For Nix changes, use
  `nix flake check --all-systems --print-build-logs`, matching Nix CI.
- Use the existing MegaLinter skills when broader repository linting is needed.
  Documentation-only changes need relevant document/link checks rather than the
  full Rust matrix.

## Handoff

Check `git diff --check` and inspect the final diff. Report which checks passed,
failed, or could not run and why. Distinguish offline compilation, database
fixture execution, live service verification, and physical Pi testing. Do not
claim the latter two from a local test run. After checks pass, rerun only when
subsequent edits or unresolved failures justify it.
