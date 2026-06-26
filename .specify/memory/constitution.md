<!-- Sync Impact Report
Version change: 1.0.0 → 1.1.0 (MINOR: material database stack change from PostgreSQL/SQLx to native_db)
Modified principles:
  - III. Type-Safe Domain Modeling → DB operations changed from SQLx queries to native_db model access
  - V. Testing-Driven Development → DB testing changed from SQLx fixtures to native_db temp instances
Added sections: None
Removed sections: None
Templates requiring updates:
  - .specify/templates/plan-template.md: ✅ No changes needed
  - .specify/templates/spec-template.md: ✅ No changes needed
  - .specify/templates/tasks-template.md: ✅ No changes needed
  - .specify/templates/commands/: No command files exist
  - README.md: ⚠ Not present — create during setup with updated DB stack
Follow-up TODOs: None
-->
# Axum Coffee Store Constitution

## Core Principles

### I. Axum-First Web Architecture
The application MUST be built with Axum as the core HTTP framework. All
routing, middleware, and request handling MUST use Axum primitives. Rust's
async runtime (Tokio) MUST back all concurrent operations. Third-party web
framework additions outside the Axum ecosystem require documented
justification.

**Rationale**: Axum provides type-safe routing, tower middleware
composability, and deep tokio integration — these are the non-negotiable
foundations of the project's architecture.

### II. Modular Page Architecture
Each page (Landing, Store, Order, Payment, History, Account) MUST be
implemented as an independent Axum module with its own routes, handlers,
templates, and tests. Cross-page shared logic MUST be extracted into a
shared module. Page modules MUST NOT have circular dependencies.

**Rationale**: Independent page modules enable parallel development,
isolated testing, and clear ownership boundaries across the six-page
coffee store structure.

### III. Type-Safe Domain Modeling
All domain entities (Product, Order, User, Payment, CartItem) MUST be
modeled as Rust structs with strong typing — no raw strings, untyped JSON
blobs, or dynamic typing for core business data. All data models MUST
derive `Serialize`, `Deserialize`, and `native_db`'s required traits
(`native_db::Model`). Database operations MUST use native_db's typed model
access — never direct file I/O or raw serialization for persistent business
data.

**Rationale**: Rust's type system is the project's primary defense against
runtime errors. native_db's derive-based model registration provides
compile-time guarantees for database access without sacrificing type
safety.

### IV. Payment Integrity & Data Security
Payment processing MUST use a dedicated, audited payment provider
integration (e.g., Stripe API) — never custom crypto or direct card
storage. All user authentication MUST use secure session management
(tower-sessions or JWT with short-lived expiration). Sensitive data in
transit MUST be served over HTTPS. No secrets, keys, or credentials MUST be
committed to version control.

**Rationale**: The coffee store handles real financial transactions and
user accounts. Security failures are not recoverable — the design MUST
prevent them by construction.

### V. Testing-Driven Development
Every page module MUST have integration tests for its public HTTP
endpoints. Domain logic MUST have unit tests covering success and failure
paths. Tests MUST be runnable via `cargo test`. Database-dependent tests
MUST use a temporary native_db instance (temp directory) — never require
an external database server.

**Rationale**: Axum's extractor-based architecture makes handler testing
straightforward. native_db's embedded nature eliminates the need for
test containers or external DB setup.

## Technology Stack & Standards

- **Runtime**: Rust stable edition (latest), Tokio async runtime
- **Web Framework**: Axum with tower middleware stack
- **Database**: native_db (embedded Rust database with serde-based models)
- **Templating**: Askama or maud for compile-time checked server-side HTML
- **Frontend**: Minimal HTMX + vanilla CSS for interactivity; no heavy JS
  framework
- **Auth**: tower-sessions with native_db-backed or memory-backed session
  store
- **Payments**: Stripe SDK integration (via async-stripe or stripe-rust)
- **Testing**: cargo test with native_db temp directory instances for
  integration tests
- **Linting/Formatting**: cargo clippy + cargo fmt, enforced in CI

## Development Workflow

- Feature branches merged via PR with at least one review
- `cargo clippy` MUST pass with no warnings before merge
- `cargo test` MUST pass for the full suite before merge
- Database schema changes MUST be handled via native_db model versioning
  — no raw SQL migration files
- Module-level doc comments on all public API surfaces
- Commit messages MUST follow Conventional Commits format
- Environment configuration via `.env` file (committed as `.env.example`
  with secrets excluded)

## Governance

This constitution defines the architectural and quality standards for the
Axum Coffee Store project. All feature implementations, refactors, and
additions MUST comply with these principles.

Amendments require:
1. A documented justification explaining why the change is necessary
2. Review and approval by at least one other contributor
3. A constitution version bump following semver conventions

The constitution SHOULD be reviewed quarterly for continued relevance.
Proposals to amend MUST be submitted before the start of a new feature
cycle.

**Version**: 1.1.0 | **Ratified**: 2026-06-26 | **Last Amended**: 2026-06-26
