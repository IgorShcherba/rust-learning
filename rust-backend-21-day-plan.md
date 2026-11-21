# Rust Backend – 21-Day Plan

**For:** TypeScript developer with backend (Next.js) and frontend (web + React Native) experience
**Time:** 3 weeks · 1.5–2 h/day (~35–40 h total)
**Goal:** Build, debug, test, explain and containerize a small REST API in Rust. The focus is on what's different in Rust, not on general programming.

---

## 0. Before Day 1 (≈30 min)

- [ ] Install Rust via [rustup](https://rustup.rs) → `rustc --version`, `cargo --version`
- [ ] Editor: **rust-analyzer** extension (VS Code / Zed / RustRover)
- [ ] `rustup component add clippy rustfmt`
- [ ] `cargo install bacon` (auto-rerun check/test on save, like a dev server)
- [ ] `cargo install rustlings` → `rustlings init`
- [ ] Docker + Docker Compose installed
- [ ] `cargo install sqlx-cli --no-default-features --features rustls,postgres` (needed in Week 2)

---

## 1. Stack

| Layer | Crate | Why |
|---|---|---|
| Async runtime | `tokio` | The de-facto async runtime |
| HTTP framework | `axum` | Plain async functions + extractors, built on Tokio/Tower |
| Middleware | `tower-http` | Tracing, CORS, timeouts, body limits |
| JSON | `serde`, `serde_json` | Derive-based (de)serialization |
| Database | `sqlx` (Postgres) | Async, compile-time checked SQL, migrations |
| Errors | `thiserror` (+ `anyhow` optional) | Typed error enums with little boilerplate |
| Validation | `validator` | Derive-based input validation |
| Config | `dotenvy` | Load `.env` |
| Logging | `tracing`, `tracing-subscriber` | Structured logs |
| Auth | `argon2`, `jsonwebtoken` | Password hashing, JWTs |
| IDs / time | `uuid`, `chrono` | Primary keys, timestamps |

Add them as you need them (the day says when). `cargo add` picks the latest version, so don't copy version numbers from old tutorials.

> ⚠️ Axum 0.8 changed a few things that older blog posts get wrong: path params are `/{id}` (not `/:id`), and custom extractors no longer need `#[async_trait]`. Prefer the official examples over random articles.

---

## 2. The project: Task Management API

One app, improved every day.

| Endpoint | Function | Added |
|---|---|---|
| `GET /health` | Health check | Day 7 |
| `POST /tasks` | Create task | Day 7 |
| `GET /tasks` | List tasks (filter + paginate) | Day 8 / 13 |
| `GET /tasks/{id}` | Get task | Day 8 |
| `PATCH /tasks/{id}` | Partial update | Day 8 / 13 |
| `DELETE /tasks/{id}` | Delete task | Day 8 |
| `POST /auth/register` | Register | Day 15 |
| `POST /auth/login` | Login → JWT | Day 16 |

**Target structure by Day 21:**

```
rust-tasks-api/
├── Cargo.toml
├── .env.example
├── docker-compose.yml
├── Dockerfile
├── migrations/
├── .sqlx/                 # offline query metadata (Day 14)
├── src/
│   ├── main.rs            # build app, start server
│   ├── lib.rs             # expose app() for tests
│   ├── config.rs
│   ├── error.rs           # AppError + IntoResponse
│   ├── state.rs           # AppState { db, config }
│   ├── auth/              # hashing, jwt, AuthUser extractor
│   ├── tasks/             # handlers.rs, models.rs, repo.rs
│   └── users/
└── tests/                 # integration tests
```

---

## 3. Daily session format

| Time | What |
|---|---|
| 20 min | **Learn:** read the listed section |
| 30 min | **Practice:** the listed Rustlings exercises (don't look at solutions) |
| 40–60 min | **Build:** the day's feature, run `cargo clippy`, commit |

From Week 2 on, Rustlings is mostly done, so give that time to building.
**Rule:** finish every day with a compiling build and a commit, even if the feature is half-done.

---

## 4. Week 1 – Enough Rust to write an API

### Day 1 – Tooling & basics
- **Learn:** Book ch. 1–3 (Cargo, variables, mutability, types, functions, control flow)
- **Practice:** Rustlings `intro`, `variables`, `functions`, `if`, `primitive_types`
- **Build:** `cargo new rust-tasks-api`, then `git init`. Write a few functions in `main.rs`. Run `bacon clippy`.
- **TS note:** `let` is immutable by default (like `const`); `let mut` is TS's `let`. Expressions without `;` are return values.

### Day 2 – Ownership & borrowing ⭐ (the big one)
- **Learn:** Book ch. 4 (read it twice)
- **Practice:** Rustlings `move_semantics`
- **Build:** Write functions that take `String`, `&String`, `&str` and `&mut String`. Watch what the compiler rejects and why.
- **TS note:** In TS everything is a shared reference with a GC. In Rust each value has one owner. Passing a value *moves* it, unless you lend it out with `&` (shared, read-only) or `&mut` (exclusive). `.clone()` is fine while learning; don't feel bad using it.

### Day 3 – Structs, enums, `match`
- **Learn:** Book ch. 5–6
- **Practice:** Rustlings `structs`, `enums`
- **Build:** Model `Task { id, title, description: Option<String>, status, created_at }` and `enum TaskStatus { Todo, InProgress, Done }`. Add `impl Task { fn new(...) }`.
- **TS note:** Rust enums are like TS discriminated unions, but checked exhaustively by `match`.

### Day 4 – `Option`, `Result`, `?`
- **Learn:** Book ch. 9
- **Practice:** Rustlings `options`, `error_handling`
- **Build:** A `TaskStore` (in a `Vec<Task>`) with `get(id) -> Option<&Task>` and `update(...) -> Result<Task, StoreError>`. Make `StoreError` an enum. Use `?`.
- **TS note:** No `throw`. Errors are values. `?` means "if it's an error, return it now".

### Day 5 – Collections, iterators, closures
- **Learn:** Book ch. 8, ch. 13
- **Practice:** Rustlings `vecs`, `hashmaps`, `iterators`
- **Build:** Switch the store to `HashMap<u64, Task>`. Add `list(status: Option<TaskStatus>)` using `.values().filter().cloned().collect()`.
- **TS note:** Iterators are lazy (like a generator chain). Nothing runs until `.collect()` or a `for` loop.

### Day 6 – Modules, traits, generics, Serde
- **Learn:** Book ch. 7, ch. 10.1–10.2 (skim 10.3 on lifetimes, don't go deep)
- **Practice:** Rustlings `modules`, `traits`, `generics`
- **Build:** Move the code into `tasks/models.rs` and `tasks/store.rs`. `cargo add serde --features derive` and `cargo add serde_json`. Derive `Serialize, Deserialize`. Add `#[serde(rename_all = "snake_case")]` on the enum. Print a task as JSON.
- **TS note:** Traits are like interfaces that you can also implement for types you didn't write.

### Day 7 – Async + first Axum server ✅ Checkpoint
- **Learn:** [Tokio tutorial](https://tokio.rs/tokio/tutorial): "Hello Tokio" and "Spawning"
- **Build:**
  ```bash
  cargo add axum
  cargo add tokio --features full
  ```
  Add `GET /health` and `POST /tasks` (returns `201` + JSON). Test them with curl.
- **TS note:** A `Future` does nothing until awaited (unlike a `Promise`, which starts right away). `#[tokio::main]` sets up the event loop that Node gives you for free.
- **✅ You should have:** a running server, Week 1 Rustlings done, and some intuition for moves vs borrows.

---

## 5. Week 2 – A real API with Postgres

### Day 8 – Routing, extractors, shared state
- **Learn:** Axum docs: `Router`, extractors (`Path`, `Query`, `Json`, `State`)
- **Build:** All five `/tasks` routes against an in-memory store: `AppState { tasks: Arc<RwLock<HashMap<Uuid, Task>>> }` passed via `.with_state()`. `cargo add uuid --features v4,serde`.
- **Watch out:** Use `tokio::sync::RwLock` if you hold the lock across `.await`. Otherwise `std::sync` is fine, but never hold a std lock across `.await` (you'll get a confusing "future is not `Send`" error).

### Day 9 – Error handling the Axum way ⭐
- **Learn:** the `error-handling` example in the Axum repo; the `thiserror` README
- **Build:** `src/error.rs` with `enum AppError { NotFound, Validation(String), Conflict(String), Unauthorized, Internal(anyhow::Error) }`. Implement `IntoResponse` so it returns a consistent `{ "error": "...", "message": "..." }` with the right status code. Handlers return `Result<Json<T>, AppError>`.
- **TS note:** This takes the place of NestJS exception filters or a Next.js `try/catch` that returns `NextResponse.json(..., { status })`.

### Day 10 – Structure, config, logging
- **Build:**
  - Split into `config.rs`, `state.rs`, `tasks/handlers.rs`, and a `lib.rs` that exposes `pub fn app(state) -> Router` (needed for tests on Day 18).
  - `cargo add dotenvy`. Load `PORT` and `RUST_LOG` from `.env`, and commit a `.env.example`.
  - `cargo add tracing tracing-subscriber --features tracing-subscriber/env-filter` and `cargo add tower-http --features trace`. Add `TraceLayer`. Add `#[tracing::instrument]` on one handler.

### Day 11 – Postgres + migrations
- **Learn:** [SQLx README](https://github.com/launchbadge/sqlx) and the `sqlx-cli` README
- **Build:**
  - `docker-compose.yml` with a `postgres` service. Add `DATABASE_URL` to `.env`.
  - `cargo add sqlx --features runtime-tokio,tls-rustls,postgres,uuid,chrono,migrate` and `cargo add chrono --features serde`.
  - `sqlx database create`, then `sqlx migrate add create_tasks`. Write the `CREATE TABLE tasks (...)` SQL and run `sqlx migrate run`.
  - Create a `PgPool` at startup and put it in `AppState`.
- **Tip:** Store `status` as `TEXT` with a `CHECK` constraint, or as a Postgres enum with `#[derive(sqlx::Type)]`. TEXT is simpler to start with.

### Day 12 – Swap the in-memory store for SQL
- **Build:** `tasks/repo.rs` with `create`, `get`, `list`, `update` and `delete`, using `sqlx::query_as!(Task, "...")`. Map `RowNotFound` to `AppError::NotFound`. Delete the HashMap store.
- **Note:** `query!` and `query_as!` check your SQL against the real database **at compile time**, so Postgres must be running and `DATABASE_URL` must be set when you build. A typo in a column name becomes a compile error. That's the payoff.

### Day 13 – Validation, PATCH, pagination
- **Build:**
  - `cargo add validator --features derive`. Add `#[validate(length(min = 1, max = 200))]` on the title. Invalid input returns `422` through `AppError::Validation`.
  - `UpdateTask` with all fields as `Option<T>`. Only change what's present (`COALESCE($1, title)` in SQL).
  - `GET /tasks?status=done&limit=20&offset=0` with a `Query<ListParams>` that has defaults and a maximum limit.

### Day 14 – Refactor & buffer ✅ Checkpoint
- Get `cargo clippy -- -D warnings` clean and run `cargo fmt`.
- Run `cargo sqlx prepare` and commit the `.sqlx/` folder, so the project builds without a live DB (needed for Docker on Day 20). Check it with `SQLX_OFFLINE=true cargo build`.
- Catch up on anything you skipped, and re-read Book ch. 4 now that you've fought the borrow checker for real.
- **✅ You should have:** full CRUD on Postgres, consistent errors, validation and structured logs.

---

## 6. Week 3 – Auth, tests, ship it

### Day 15 – Users & registration
- **Build:** a migration for `users (id, email UNIQUE, password_hash, created_at)` and a `tasks.user_id` foreign key. `cargo add argon2`. `POST /auth/register` hashes with Argon2. A duplicate email returns `409` (match on the Postgres unique-violation error code `23505`). Never return `password_hash` from the API: use a separate response struct.

### Day 16 – Login & JWT
- **Build:** `cargo add jsonwebtoken` (if it asks for a crypto backend, enable the `rust_crypto` feature). `POST /auth/login` verifies the hash and returns `{ "access_token": "..." }`. Claims: `sub` (user id), `exp`. Load `JWT_SECRET` from config. A wrong email and a wrong password return the **same** `401`.

### Day 17 – Auth extractor & per-user data
- **Build:** `struct AuthUser { id: Uuid }` with `impl FromRequestParts<AppState>`. It reads `Authorization: Bearer ...`, verifies the token and returns `AppError::Unauthorized` on failure. Add `user: AuthUser` to every `/tasks` handler and scope every query with `WHERE user_id = $n`. Another user's task returns `404` (don't reveal that it exists).
- **TS note:** This takes the place of a NestJS guard or Next.js middleware. Requiring `AuthUser` in a handler's arguments protects that route, and the compiler enforces it.

### Day 18 – Testing
- **Learn:** Book ch. 11; the `testing` example in the Axum repo
- **Build:**
  - Unit tests (`#[cfg(test)] mod tests`) for JWT encode/decode and password hashing.
  - Integration tests in `tests/` using `#[sqlx::test]`, which gives each test a fresh migrated database. Build the router with `app(state)` and call it with `tower::ServiceExt::oneshot` (`cargo add --dev tower --features util` and `cargo add --dev http-body-util`).
  - Cover at least: register → login → create → list → another user can't see it → 401 without a token.

### Day 19 – Middleware & hardening
- **Build:** add tower-http features `cors,timeout,limit,request-id`.
  - CORS for your web or React Native dev origin
  - Request timeout and body size limit
  - Request ID added to tracing spans
  - Graceful shutdown with `axum::serve(...).with_graceful_shutdown(...)` on Ctrl-C / SIGTERM
  - Make `/health` check the DB (`SELECT 1`)

### Day 20 – Docker
- **Build:**
  - Multi-stage `Dockerfile`: a `rust` image builds with `SQLX_OFFLINE=true cargo build --release`, and a slim runtime image (`debian:bookworm-slim` or distroless) copies only the binary.
  - Run migrations at startup with `sqlx::migrate!().run(&pool)`.
  - `docker compose up` starts the app and Postgres. Use a `healthcheck` on Postgres plus `depends_on: condition: service_healthy`.
  - Optional: `cargo-chef` for faster builds through layer caching.

### Day 21 – Polish & retrospective ✅ Final checkpoint
- Write a README covering setup, env vars, endpoints, how to run tests, and how to run with Docker.
- Add an `api.http` (REST Client / Bruno) or curl collection for every endpoint.
- Optional: call the API from a small Next.js page or React Native screen. This plays to your strengths.
- Write a "Not production-ready yet" section: refresh tokens, rate limiting, HTTPS, secrets management, CI, observability.
- **✅ You should be able to:** explain every file, add a new endpoint without help, and read compiler errors calmly.

---

## 7. TypeScript → Rust cheat sheet

| TypeScript / Node | Rust / Axum | Note |
|---|---|---|
| `interface` / `type` | `struct` | |
| Discriminated union | `enum` + `match` | Exhaustive by default |
| `T \| null \| undefined` | `Option<T>` | Rust has no null |
| `throw` / `try/catch` | `Result<T, E>` + `?` | Errors are values |
| `Promise<T>` | `impl Future<Output = T>` | Lazy: nothing runs until awaited |
| Node event loop | Tokio runtime | Explicit via `#[tokio::main]` |
| `JSON.parse` / zod | `serde` + `validator` | Parsing happens when the extractor runs |
| npm / package.json | Cargo / Cargo.toml | |
| Prisma / TypeORM | SQLx | SQLx is **typed raw SQL**, not an ORM (closer to Kysely). ORMs: SeaORM, Diesel |
| Express / Next middleware | Tower layers | |
| NestJS guard | Custom extractor (`FromRequestParts`) | |
| Exception filter | `impl IntoResponse for AppError` | |
| Jest / Vitest | `cargo test` | Built in |
| ESLint / Prettier | `clippy` / `rustfmt` | |
| `nodemon` | `bacon` / `cargo watch` | |

---

## 8. Common traps (read when stuck)

1. **"value borrowed here after move"**: you passed ownership away. Borrow with `&` instead, or `.clone()` for now.
2. **"future cannot be sent between threads safely"**: you're holding a non-`Send` value (often a `std::sync::MutexGuard`) across `.await`. Drop it before the await, or use `tokio::sync`.
3. **SQLx macro errors at build time**: Postgres isn't running, `DATABASE_URL` is missing, or there's a pending migration. In Docker or CI, set `SQLX_OFFLINE=true` and commit `.sqlx/`.
4. **Handler "doesn't implement Handler"**: usually an argument order issue (`Json` / body extractors must be **last**) or a return type that doesn't implement `IntoResponse`. The `#[axum::debug_handler]` attribute gives much better error messages.
5. **Old tutorials**: `/:id` paths and `#[async_trait]` on extractors are pre-0.8 syntax.
6. **Lifetime rabbit holes**: if you're writing `<'a>` everywhere, use owned types (`String` instead of `&str`) in your structs and move on.

---

## 9. Resources (in priority order)

1. [The Rust Programming Language](https://doc.rust-lang.org/book/): ch. 1–11, 13
2. [Rustlings](https://rustlings.rust-lang.org/): Week 1 companion
3. [Tokio tutorial](https://tokio.rs/tokio/tutorial): first few chapters
4. [Axum docs](https://docs.rs/axum/latest/axum/) and [examples](https://github.com/tokio-rs/axum/tree/main/examples): especially `error-handling`, `jwt`, `sqlx-postgres`, `testing`
5. [SQLx docs](https://docs.rs/sqlx/latest/sqlx/)
6. *Zero To Production in Rust* (Luca Palmieri): reference for Week 2–3 topics (testing, config, telemetry, Docker). It uses actix-web, but the concepts carry over.

**Skip for now:** advanced lifetimes, writing macros, `unsafe`, microservices, gRPC, ORMs.

---

## 10. After Day 21

- Database transactions (`pool.begin()`), connection pool tuning
- Refresh tokens and rate limiting (`tower_governor`)
- CI with GitHub Actions: `fmt --check`, `clippy`, `test` with a Postgres service
- OpenAPI docs (`utoipa`)
- Deeper async: `select!`, channels, background jobs
- Deploy to Fly.io / Railway / a VPS

---

## Progress tracker

**Week 1:** - [ ] D1 - [ ] D2 - [ ] D3 - [ ] D4 - [ ] D5 - [ ] D6 - [ ] D7 ✅
**Week 2:** - [ ] D8 - [ ] D9 - [ ] D10 - [ ] D11 - [ ] D12 - [ ] D13 - [ ] D14 ✅
**Week 3:** - [ ] D15 - [ ] D16 - [ ] D17 - [ ] D18 - [ ] D19 - [ ] D20 - [ ] D21 ✅
