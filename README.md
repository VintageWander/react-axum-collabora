# React + Axum + Collabora
This is an example repository to demonstrate how to integrate Collabora into your application. Tech stack is React + Axum

The source code structures a bit weird, it is TypeScript and Rust co-locate together for easier management
## How to run
### 1. Install dependencies
```zsh
bun install
```
### 2. Setup
Check the [compose.infra.yml](./compose.infra.yml)

Use the commented [`extra_params`](./compose.infra.yml#L38) instead of the [`extra_params`](./compose.infra.yml#L29) above if you don't have self-signed certificates

Adjust these points to `http` as well
- [`API_URL`](./src/global/types/api.ts)
- [`FRONTEND_URL`](./.env.sample#L7)
- [`COLLABORA_URL`](./.env.sample#L15)
### 2. Build
```zsh
bun run build
```
```zsh
SQLX_OFFLINE=true cargo build --release
```
### 3. Run
Open 2 terminals
```zsh
bun preview
```
```zsh
cargo run --release
```
