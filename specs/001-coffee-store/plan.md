# Implementation Plan: Coffee Store MVP

**Branch**: `001-coffee-store` | **Date**: 2026-06-26 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/001-coffee-store/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/plan-template.md` for the execution workflow.

## Summary

Build a coffee store web application with guest-first checkout (email only, no account required),
covering 6 pages: Landing, Store, Order, Payment, History, and Account. The server renders HTML
server-side with HTMX for interactivity. Cart persistence uses session-based caching for guest
abandoned cart recovery. No external database — embedded native_db for all persistence.

## Technical Context

**Language/Version**: Rust stable (latest edition)

**Primary Dependencies**: Axum (HTTP framework), tower (middleware), native_db (embedded DB),
serde (serialization), tokio (async runtime), askama or maud (templates), tower-sessions
(session management), stripe-rust (payment processing)

**Storage**: native_db (embedded Rust database, no external server required)

**Testing**: cargo test with native_db temp instances for integration tests

**Target Platform**: Linux server

**Project Type**: Web service (SSR HTML with HTMX)

**Performance Goals**: Standard web expectations — pages render in under 200ms, checkout flow
completable within 5 minutes including user input time

**Constraints**: No external database server; all data stored embedded via native_db. No
JavaScript framework — HTMX + vanilla CSS only. Guest users identified by session token, not
auth credentials.

**Scale/Scope**: Single-server deployment, moderate traffic (hundreds to low thousands of
concurrent visitors)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Axum-First Web Architecture | ✅ PASS | Axum + tower middleware + tokio |
| II. Modular Page Architecture | ✅ PASS | Each of 6 pages as independent Axum module |
| III. Type-Safe Domain Modeling | ✅ PASS | native_db models with serde derives |
| IV. Payment Integrity & Security | ✅ PASS | Stripe integration, no raw card storage |
| V. Testing-Driven Development | ✅ PASS | Per-module integration tests with native_db temp instances |

No violations. All principles satisfied by the proposed architecture.

## Project Structure

### Documentation (this feature)

```text
specs/001-coffee-store/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
└── tasks.md             # Phase 2 output (/speckit.tasks)
```

### Source Code (repository root)

```text
src/
├── main.rs              # Entry point, router setup
├── app.rs               # App state, shared dependencies
├── pages/
│   ├── mod.rs
│   ├── landing/         # Landing page (brand intro, CTA)
│   ├── store/           # Product listing, categories
│   ├── order/           # Cart + checkout flow
│   ├── payment/         # Payment processing page
│   ├── history/         # Order lookup by email or logged-in user
│   └── account/         # Profile management (for registered users)
├── common/
│   ├── mod.rs
│   ├── models/          # Domain models (Product, Order, Cart, User, etc.)
│   ├── db.rs            # native_db database initialization
│   ├── session.rs       # Session management helpers
│   ├── email.rs         # Email sending
│   └── stripe.rs        # Stripe payment integration
├── templates/           # Askama/maud template files
│   ├── layout/
│   ├── landing/
│   ├── store/
│   ├── order/
│   ├── payment/
│   ├── history/
│   └── account/
└── assets/
    ├── css/
    └── js/              # Minimal HTMX-driven interactivity

tests/
├── integration/
│   ├── landing_test.rs
│   ├── store_test.rs
│   ├── order_test.rs
│   ├── payment_test.rs
│   ├── history_test.rs
│   └── account_test.rs
└── unit/
    ├── models_test.rs
    └── db_test.rs
```

**Structure Decision**: Single Axum web application with modular page architecture — each of the
6 pages is an independent module under `src/pages/`. Shared domain logic lives in `src/common/`.
This follows Constitution Principle II (Modular Page Architecture).

## Complexity Tracking

No constitutional violations to justify.
