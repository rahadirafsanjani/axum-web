# Research: Coffee Store MVP

## Technology Decisions

### Language & Runtime

**Decision**: Rust stable (latest edition) + Tokio async runtime
**Rationale**: Required by Constitution Principle I (Axum-First) — Axum is built on tokio.
Rust's type safety and performance are well-suited for a payment-handling web service.
**Alternatives considered**: None — constitution mandates Axum/Rust.

### Web Framework

**Decision**: Axum with tower middleware stack
**Rationale**: Constitution Principle I mandates Axum-first architecture. Axum provides
type-safe routing, tower middleware composability, and native tokio integration.
**Alternatives considered**: Actix-web (rejected — constitution mandates Axum).

### Database

**Decision**: native_db (embedded Rust database)
**Rationale**: Constitution v1.1.0 mandates native_db for all persistence. native_db is
an embedded key-value/document store that pairs naturally with serde — models derive
`Serialize`, `Deserialize`, and native_db's `Model` trait. No external database server
needed, simplifying deployment and testing (temp instances for tests).
**Alternatives considered**: PostgreSQL + SQLx (replaced by native_db via constitution
amendment), SQLite + rusqlite (rejected — native_db provides serde-native model
registration).

### Templating

**Decision**: Askama (compile-time checked templates)
**Rationale**: Askama provides compile-time template rendering with type safety —
template variables are checked at compile time. This aligns with the project's
type-safety-first approach (Constitution Principle III).
**Alternatives considered**: maud (similar compile-time approach, proc-macro based),
tera (runtime templates — rejected, less type safety).

### Frontend Interactivity

**Decision**: HTMX + vanilla CSS
**Rationale**: Constitution specifies "minimal HTMX + vanilla CSS; no heavy JS framework."
HTMX allows dynamic page updates (cart updates, order status polling) without writing
JavaScript. Keeps the server responsible for all rendering logic.
**Alternatives considered**: None — constitution mandates this approach.

### Session Management

**Decision**: tower-sessions with native_db-backed session store
**Rationale**: Constitution specifies tower-sessions. Native DB backing keeps session
data embedded alongside other application data — no Redis or external session store needed.
**Alternatives considered**: Memory-backed sessions (rejected — lost on restart),
JWT (stateless but can't invalidate server-side).

### Payments

**Decision**: stripe-rust crate for Stripe integration
**Rationale**: Constitution Principle IV mandates "dedicated, audited payment provider."
Stripe is the industry standard for online payments. The stripe-rust crate provides
typed API bindings.
**Alternatives considered**: None — Stripe is the standard choice per constitution.

### Guest Cart Caching Strategy

**Decision**: Session-based cart cache tied to a unique visitor token stored in the
browser (client-side cookie), persisted server-side in native_db
**Rationale**: Guest users have no account, so carts must be associated with a session
token rather than a user ID. When a visitor first arrives, a token is generated and
stored both as a cookie and associated with their native_db session record. The cart
is keyed by this token in native_db. This survives browser restarts and spans days
(based on token lifetime). On return, the token is read from the cookie and the
cached cart is loaded. Price/availability is re-validated against current product data
before presenting the cart.
**Alternatives considered**: LocalStorage-only cart (rejected — lost on browser clear,
can't recover across devices), Server-side only with email lookup (rejected — requires
email input before seeing cart).

### Architecture Pattern

**Decision**: Modular Axum router with per-page module registration
**Rationale**: Constitution Principle II mandates independent page modules. Each page
registers its own routes on the shared Axum router. Shared state (DB handle, session
store, Stripe client) is injected via Axum's `State` extractor.
**Alternatives considered**: Monolithic handler file (rejected — violates modular page
principle).

## Key Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| axum | latest | HTTP framework |
| tokio | latest | Async runtime |
| tower | latest | Middleware |
| native_db | latest | Embedded database |
| serde | latest | Serialization |
| serde_json | latest | JSON support |
| askama | latest | Compile-time templates |
| tower-sessions | latest | Session management |
| tower-sessions-native_db | latest | native_db session store |
| stripe-rust | latest | Payment processing |
| lettre | latest | Email sending |
| reqwest | latest (dev) | HTTP testing |
