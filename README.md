# Home Power Monitor Analytics

A Rust service for exploring devices, power readings, energy usage, data quality,
and costs from the Home Power Monitor PostgreSQL database. It exposes a REST API
and MCP tools through the same HTTP server. An optional read-only relay retrieves
live readings and display state from the monitor service.

Stored analytics include coverage and gap information. Energy values use Wh,
power uses W, and calendar periods use UTC. Cost calculations accept a supplied
flat tariff and standing charge; incomplete readings remain identifiable in the
results. Runnable requests are available in [examples](examples/), including an
[MCP analysis prompt](examples/mcp-agent-prompt.md).

## Architecture

```mermaid
flowchart LR
    client["REST client"] --> rest
    agent["MCP client"] --> mcp
    subgraph analytics["Home Power Monitor Analytics · one Axum server"]
        mcp["MCP transport /mcp"] --> rest["REST routes and shared handlers"]
        rest --> queries["SQL queries and analytics"]
        rest --> relay["Read-only monitor relay"]
    end
    queries --> db[("PostgreSQL")]
    relay --> monitor["Home Power Monitor HTTP service"]
    monitor -->|"Owns schema migrations and stores readings"| db
```

REST routes are registered in `src/http/endpoints.rs`. MCP tools in
`src/http/mcp/` invoke those routes in-process, sharing request validation and
schemas from `src/http/types/`. Database configuration and models live in
`src/database/types/`, and SQL queries in `src/queries/`.

The monitor repository owns database migrations under `src/migrations/`.
Analytics requires a compatible monitor database to run and does not create or
migrate it. Relay requests use `MONITOR_BASE_URL`; leaving it unset disables the
relay while stored analytics remain available.

## Environment setup

### Development tools

The Nix development shell supplies Rust 1.97.1, Cargo, rustfmt, Clippy, SQLx CLI,
and native build dependencies:

```sh
nix develop
```

### Configuration

Use the `.env` file in the repository root to configure the service.

`SQLX_OFFLINE=true` allows compilation using the committed `.sqlx/` metadata
without a database connection. Running the service still requires PostgreSQL.
For SQLx macro changes, refresh metadata against a compatible development schema
using `DATABASE_URL=... SQLX_OFFLINE=false cargo sqlx prepare`.

To enable live readings, optionally set `MONITOR_BASE_URL` to the monitor's HTTP
base URL, for example `http://127.0.0.1:8080`. Use a different port for analytics
when both services run on the same host.

### Build and run

From the repository root, with the development environment and configuration set:

```sh
cargo build --locked --all-targets --all-features
cargo run --locked
```

In another terminal, check the service using the configured analytics port:

```sh
curl http://127.0.0.1:8081/health
curl http://127.0.0.1:8081/ready
curl http://127.0.0.1:8081/devices
```

`/health` queries the devices table and `/ready` checks database access. An MCP client can
connect to `http://127.0.0.1:8081/mcp` and discover tool input schemas through
`tools/list`.

For remote MCP access, set `HTTP_MCP_ALLOWED_HOSTS` to the comma-separated
server hostnames or `host:port` values clients use. This validates the request's
Host header, not the client's IP address: allowing PiHall lets any LAN client
connect using that name. The default accepts loopback hosts.

For deployment alongside the monitor on PiHall, use a separate analytics port:

```dotenv
HTTP_BIND_ADDRESS=0.0.0.0
HTTP_PORT=4000
HTTP_MCP_ALLOWED_HOSTS=localhost,127.0.0.1,pihall,pihall:4000,pihall.local,pihall.local:4000
MONITOR_BASE_URL=http://127.0.0.1:8080
```

Clients can then connect to `http://pihall:4000/mcp` or
`http://pihall.local:4000/mcp`, depending on local name resolution. If clients
connect by PiHall's LAN IP address, also add that address and `address:4000` to
`HTTP_MCP_ALLOWED_HOSTS`. For Docker, publish `4000:4000` for LAN access and set
`MONITOR_BASE_URL` to an address reachable from the analytics container.

Requests with a browser `Origin` header are rejected. REST and MCP have no
built-in authentication. Binding to `0.0.0.0` listens on every IPv4 interface;
restrict access to the trusted LAN using the host firewall and avoid router
port forwarding. The allowed-host list does not enforce a LAN subnet boundary.

### Docker development

The `dev` image contains the Rust toolchain and build dependencies. It stays
running so commands can be executed inside it:

```sh
docker build --target dev -t home-power-monitor-analytics:dev .
docker run -d --name analytics-dev --env-file .env \
  -e HTTP_BIND_ADDRESS=0.0.0.0 -e HTTP_PORT=8081 \
  -p 127.0.0.1:8081:8081 home-power-monitor-analytics:dev
docker exec analytics-dev cargo build --locked --all-features
docker exec -it analytics-dev cargo run --locked --all-features
```

Inside Docker, use database and monitor addresses reachable from the container.
On Docker Desktop, `host.docker.internal` reaches the host; `127.0.0.1` refers to
the container itself. The image excludes `.env`, so pass it with `--env-file`.
For host editing, add `--mount type=bind,src="$PWD",dst=/app` and
`--mount type=volume,src=analytics-dev-target,dst=/app/target` to `docker run`.

### Local development with Docker Compose

The [Compose example](examples/compose.yaml) runs Analytics and a disposable
PostgreSQL 17 database. Use Docker Compose v2 and a Git checkout on a platform
supported by the native Rust development image (for example, Linux amd64).
The first build downloads dependencies and the first start compiles Analytics.

From the repository root, point `MONITOR_MIGRATIONS` at the absolute path to
[the monitor's SQL migrations](https://github.com/ScottGibb/Home-Power-Monitor/tree/main/src/migrations)
in a trusted Home-Power-Monitor checkout. The PostgreSQL container must be able
to read the directory and SQL files. It runs them on startup to create the
schema. Analytics cannot initialize an empty database itself.

```sh
cd examples
export MONITOR_MIGRATIONS=/absolute/path/to/Home-Power-Monitor/src/migrations
export DATABASE_PASSWORD=example-only
docker compose config --quiet
docker compose up --build -d
docker compose logs -f analytics
```

Use a disposable password. Compose passes it to both services. Analytics uses
`DATABASE_IP_ADDRESS=postgres` (the Compose service name), `DATABASE_PORT=5432`,
`DATABASE_NAME=analytics` and `DATABASE_USERNAME=analytics`. PostgreSQL has no
published host port. Analytics binds to `0.0.0.0:8081` inside its container and
publishes only on host loopback. The relay is optional. To enable it, export
`MONITOR_BASE_URL` before startup with a URL reachable from the container,
such as `http://host.docker.internal:8080` on Docker Desktop.

Once the server is listening, press Ctrl+C to stop following logs. Check
connectivity and the schema, then remove both containers from the same shell.

```sh
curl -fsS http://127.0.0.1:8081/ready
curl -fsS http://127.0.0.1:8081/health
docker compose down
```

A fresh schema has no devices, so `devices_available: false` is expected.
PostgreSQL stores data in memory. Stopping its container discards all test data.

### Tests

The standard checks compile examples and run tests without a database:

```sh
cargo fmt --check
SQLX_OFFLINE=true cargo clippy --locked --all-targets --all-features -- -D warnings
SQLX_OFFLINE=true cargo test --locked --all-targets --all-features
```

### Disposable PostgreSQL fixture tests

The standard test command skips the PostgreSQL fixtures. To run them, start a
temporary database in one terminal:

```sh
docker run --rm --name analytics-fixtures \
  --publish 127.0.0.1:55432:5432 \
  --mount type=tmpfs,destination=/var/lib/postgresql/data \
  --env POSTGRES_USER=postgres --env POSTGRES_PASSWORD=postgres \
  --env POSTGRES_DB=analytics_test postgres:17-alpine
```

Once PostgreSQL reports it is ready, run from the repository root in another
terminal. Explicit connection fields override the local `.env`:

```sh
DATABASE_IP_ADDRESS=127.0.0.1 DATABASE_PORT=55432 \
DATABASE_NAME=analytics_test DATABASE_USERNAME=postgres DATABASE_PASSWORD=postgres \
SQLX_OFFLINE=true cargo test --locked --lib --all-features -- --ignored
```

Stop the container with Ctrl-C after testing, including after a failure. `--rm`
removes it, and database data uses temporary memory. If port 55432 is occupied,
choose another loopback port and set `DATABASE_PORT` to match. The fixtures create
temporary tables, not the full monitor schema needed for running the service or
regenerating SQLx metadata. CI provisions its own PostgreSQL test instance.

### Raspberry Pi builds

For native binaries, install Docker and `cross` (`cargo install cross --locked`)
and select the target matching the Pi operating system:

```sh
cross build --locked --release --all-features --target aarch64-unknown-linux-gnu
cross build --locked --release --all-features --target armv7-unknown-linux-gnueabihf
```

Use ARM64 for a 64-bit OS or ARMv7 for a 32-bit OS. Binaries are written to
`target/<target>/release/home_power_monitor_analytics` and require compatible
glibc and OpenSSL runtimes. `Cross.toml` supplies cross-build dependencies.

For a production image with its runtime libraries bundled, choose `linux/arm64`
or `linux/arm/v7`:

```sh
docker buildx build --platform linux/arm64 --target prod --load \
  -t home-power-monitor-analytics:local .
```

The production image runs the API as a non-root user. Supply runtime configuration
with `--env-file` and publish the configured HTTP port. CI also builds both Pi
architectures and produces image archives and checksums as workflow artifacts;
releases attach those archives to the release tag.
