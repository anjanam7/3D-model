# How to deploy forma-server over HTTP and Docker

Use this guide to build, configure, and call `forma-server`, Forma's opt-in, zero-dependency HTTP/1.1 geometry microservice.

`forma-server` is excluded from Cargo's `default-members` so core CLI/MCP builds stay minimal. It disables host filesystem access (`allow_fs_import = false`), caps script size (`max_statements = 1024`), enforces a `16 MiB` body limit, and processes jobs across a bounded worker pool.

## Option A: Build and run natively with Cargo

Build the server explicitly with `-p forma-server`:

```bash
cargo build --release -p forma-server
./target/release/forma-server --bind 127.0.0.1:8080 --workers 4
```

You can also configure bind address and worker count through environment variables:

```bash
FORMA_BIND=0.0.0.0:8080 FORMA_WORKERS=4 ./target/release/forma-server
```

Verify the server is live:

```bash
curl -s http://127.0.0.1:8080/health
```

Expected response:

```json
{"status":"ok","version":"0.4.2","workers":4}
```

## Option B: Build and run the minimal `scratch` Docker image

The repository `Dockerfile` compiles static `x86_64-unknown-linux-musl` binaries (`forma-server` and `forma`) and copies them into `FROM scratch` with `FORMA_BIND=0.0.0.0:8080` and port `8080` exposed:

```bash
docker build -t forma-server:0.4.2 .
docker run --rm -p 8080:8080 -e FORMA_WORKERS=4 forma-server:0.4.2
```

Prebuilt static Linux musl tarballs are also published on `server-v*` release tags via `.github/workflows/server-release.yml`.

## Evaluate a script and receive a binary mesh or render

Send `POST /v1/eval` with `format` set to `"glb"`, `"obj"`, `"stl"`, `"3mf"`, `"step"`, `"png"`, or `"svg"` to receive binary output plus `X-Forma-*` invariant headers:

```bash
curl -sS -D - http://127.0.0.1:8080/v1/eval \
  -H 'Content-Type: application/json' \
  -d '{
    "code": "p = box(40, 20, 6) | cut(cyl(5, 10)) | bevel(vertical, 1.5)",
    "unit": "mm",
    "strict": true,
    "format": "glb"
  }' \
  -o bracket.glb
```

Inspect the response headers for geometry telemetry:

- `X-Forma-Exec-Ms`: server-side execution time in milliseconds.
- `X-Forma-Watertight`: `true` or `false`.
- `X-Forma-NonManifold`: count of non-manifold edges.
- `X-Forma-Verts` / `X-Forma-Faces`: output vertex and face counts.

Set `"format": "json"` (the default) when you only need `ok`, `elapsed_ms`, observation `text`, and `parts` invariants.

## Pass external meshes safely without host disk access

Because `forma-server` sets `allow_fs_import = false`, `load("...")` only reads keys supplied in the request's `assets` base64 map:

```bash
MESH_B64=$(base64 -w0 input.glb)
curl -sS http://127.0.0.1:8080/v1/eval \
  -H 'Content-Type: application/json' \
  -d "{
    \"code\": \"p = load(\\\"input.glb\\\") | decimate(ratio=0.5)\",
    \"format\": \"glb\",
    \"assets\": { \"input.glb\": \"$MESH_B64\" }
  }" \
  -o lod.glb
```

For single-asset cleanup without writing a script, call `POST /v1/process`:

```bash
curl -sS http://127.0.0.1:8080/v1/process \
  -H 'Content-Type: application/json' \
  -d "{
    \"asset_base64\": \"$MESH_B64\",
    \"input_format\": \"glb\",
    \"output_format\": \"glb\",
    \"yup\": true,
    \"center_z0\": true,
    \"decimate\": 0.5
  }" \
  -o cleaned.glb
```

## Handle concurrency and backpressure in production

- Worker count defaults to `available_parallelism().clamp(1, 8)` and can be tuned up to `64` via `--workers` or `FORMA_WORKERS`.
- The request queue is bounded to `workers * 8` pending jobs. When saturated, `forma-server` immediately returns `503 Service Unavailable` with JSON error `"worker queue saturated"` so an upstream load balancer can shed load or retry.
- Do not send `Transfer-Encoding: chunked` requests; `forma-server` requires `Content-Length` and returns `501 Not Implemented` for chunked bodies.
- Place `forma-server` behind a TLS-terminating reverse proxy (such as Caddy, nginx, or Envoy) when exposing it beyond loopback.

## Related references

- [Reference: MCP, JS/TS, and HTTP APIs](../reference/apis.md)
- [Explanation: Architecture](../explanation/architecture.md)
