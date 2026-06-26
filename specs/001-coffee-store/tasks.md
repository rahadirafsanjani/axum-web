---

description: "Task list for Coffee Store MVP implementation"
---

# Tasks: Coffee Store MVP

**Input**: Design documents from `specs/001-coffee-store/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/

**Tests**: Tests are included per user story.

**Organization**: Tasks are grouped by user story to enable independent implementation
and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Single Rust web project** at repository root: `src/`, `tests/`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Initialize Cargo project with all dependencies (axum, tokio, tower, native_db,
      serde, serde_json, askama, tower-sessions, stripe-rust, lettre, reqwest-dev) in
      `Cargo.toml`
- [x] T002 [P] Create project directory structure: `src/pages/{landing,store,order,payment,
      history,account}/`, `src/common/`, `src/templates/{layout,landing,store,order,payment,
      history,account}/`, `src/assets/{css,js}/`, `tests/integration/`, `tests/unit/`,
      `.env.example`
- [x] T003 [P] Configure linting and formatting: `rustfmt.toml`, clippy in CI

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [ ] T004 [P] Create shared application state and database initialization in
      `src/common/db.rs` — native_db instance, database path from env
- [ ] T005 [P] Implement domain data models in `src/common/models.rs` — Product, Cart,
      CartItem, Order, OrderItem, User, Session with serde + native_db derives
- [ ] T006 [P] Implement error handling types and response helpers in `src/common/errors.rs`
      — AppError enum, IntoResponse impl, error templates
- [ ] T007 [P] Set up Axum router skeleton with tower middleware (logging, sessions,
      static assets) in `src/main.rs` and `src/app.rs`
- [ ] T008 [P] Implement session management integration in `src/common/session.rs` —
      tower-sessions with native_db store, session key for guest cart caching
- [ ] T009 [P] Create base HTML layout templates (header, nav, footer) in
      `src/templates/layout/` — Askama base template with HTMX + CSS includes
- [ ] T010 [P] Set up static asset serving and minimal CSS boilerplate in
      `src/assets/css/` and `src/assets/js/` (HTMX loaded from CDN)
- [ ] T011 Configure environment variable loading from `.env` in `src/common/config.rs`

**Checkpoint**: Foundation ready — user story implementation can now begin

---

## Phase 3: User Story 1 - Guest buys coffee (Priority: P1) 🎯 MVP

**Goal**: A brand-new visitor can browse products, add to cart, enter their email, pay,
and receive a receipt — no account creation at any step.

**Independent Test**: Start from landing, click through to store, add product to cart,
enter email in checkout, complete payment, see confirmation.

### Tests for User Story 1

> **NOTE**: Write these tests FIRST, ensure they FAIL before implementation

- [ ] T012 [P] [US1] Integration test for landing page in `tests/integration/landing_test.rs`
      — GET `/` returns 200, contains brand intro and CTA
- [ ] T013 [P] [US1] Integration test for store page in `tests/integration/store_test.rs`
      — GET `/store` returns 200, shows products; product detail page works
- [ ] T014 [P] [US1] Integration test for cart operations in `tests/integration/order_test.rs`
      — add item, update quantity, remove item, view cart
- [ ] T015 [P] [US1] Integration test for checkout and payment flow in
      `tests/integration/payment_test.rs` — checkout with email, place order, payment
      confirm, view confirmation

### Implementation for User Story 1

- [ ] T016 [US1] Implement Landing page module in `src/pages/landing/` — route `GET /`,
      handler returns landing HTML with brand intro and "Shop Now" CTA
- [ ] T017 [P] [US1] Implement Store page module in `src/pages/store/` — routes `GET /store`
      and `GET /store/{product_id}`, handlers render product grid and product detail
- [ ] T018 [P] [US1] Implement Cart module in `src/pages/order/` — routes `GET /order/cart`,
      `POST /order/cart/add`, `POST /order/cart/update`, `POST /order/cart/remove` with
      session-based cart caching (FR-013, FR-016)
- [ ] T019 [US1] Implement Checkout page in `src/pages/order/` — route `GET /order/checkout`,
      email input form (no password), order summary
- [ ] T020 [US1] Implement Place Order in `src/pages/order/` — route `POST /order/place`,
      creates Order from cart, redirects to payment
- [ ] T021 [US1] Implement Payment page in `src/pages/payment/` — route `GET /payment`,
      Stripe payment form; route `POST /payment/confirm`, processes payment, creates
      order confirmation
- [ ] T022 [US1] Implement Order Confirmation page in `src/pages/order/` — route
      `GET /order/confirmation/{order_id}`, shows order details, triggers receipt email
- [ ] T023 [US1] Implement Email module in `src/common/email.rs` — send receipt via lettre
      (FR-007, FR-004)
- [ ] T024 [US1] Implement product seed data script in `src/common/seed.rs` — populate
      initial coffee products on first run
- [ ] T025 [US1] Add cart re-validation on return (FR-015) — check item availability and
      price when loading cached cart

**Checkpoint**: User Story 1 complete — guest can buy coffee end-to-end

---

## Phase 4: User Story 2 - Guest looks up past orders (Priority: P2)

**Goal**: A returning guest can enter their email on the history page and see their past
orders with status and details.

**Independent Test**: Place an order as guest (US1), then go to history page, enter the
same email, see the order listed.

### Tests for User Story 2

> **NOTE**: Write these tests FIRST, ensure they FAIL before implementation

- [ ] T026 [P] [US2] Integration test for history page in `tests/integration/history_test.rs`
      — email lookup returns matching orders, no-match shows empty message, order detail
      page renders correctly

### Implementation for User Story 2

- [ ] T027 [P] [US2] Implement History page module in `src/pages/history/` — route
      `GET /history` (email input), `POST /history/lookup` (redirect to filtered view)
- [ ] T028 [US2] Implement History order detail in `src/pages/history/` — route
      `GET /history/{order_id}`, shows full order details with status timeline
- [ ] T029 [US2] Add secondary index on Order.email for fast guest lookup

**Checkpoint**: User Stories 1 AND 2 both work independently

---

## Phase 5: User Story 3 - Returning customer creates an account (Priority: P3)

**Goal**: Frequent buyers can optionally create an account, link past guest orders, and
manage their profile.

**Independent Test**: Guest places an order, registers with the same email, logs in,
sees the order linked to their account, edits profile.

### Tests for User Story 3

> **NOTE**: Write these tests FIRST, ensure they FAIL before implementation

- [ ] T030 [P] [US3] Integration test for account registration in
      `tests/integration/account_test.rs` — register, login, logout, profile update,
      linked order history

### Implementation for User Story 3

- [ ] T031 [P] [US3] Implement Account registration in `src/pages/account/` — route
      `GET /account/register`, `POST /account/register`, create User, link past orders
      by email
- [ ] T032 [P] [US3] Implement Login/Logout in `src/pages/account/` — routes
      `GET /account/login`, `POST /account/login`, `POST /account/logout`, session
      auth flow
- [ ] T033 [US3] Implement Account page in `src/pages/account/` — route `GET /account`,
      profile edit form; route `POST /account/update`, save changes
- [ ] T034 [US3] Add logged-in redirects — pre-fill email on checkout, auto-show orders
      on history page without email input

**Checkpoint**: All user stories independently functional

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [ ] T035 [P] Add unit tests for domain model validation in `tests/unit/models_test.rs`
- [ ] T036 [P] Add unit tests for database initialization and queries in
      `tests/unit/db_test.rs`
- [ ] T037 Run quickstart.md validation — verify all curl-based scenarios work
- [ ] T038 [P] Full `cargo clippy` pass — zero warnings before merge
- [ ] T039 [P] Security hardening — verify no secrets in env, no debug leaks in production
      templates, CSRF protection on POST routes
- [ ] T040 Code cleanup — remove debug logs, ensure consistent error pages

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion — BLOCKS all user stories
- **User Stories (Phase 3–5)**: All depend on Foundational phase completion
- **Polish (Phase 6)**: Depends on all desired user stories being complete

### User Story Dependencies

- **US1 (P1)**: Can start after Foundational — no dependencies on other stories
- **US2 (P2)**: Can start after Foundational — depends on Order data from US1 but is
  independently testable (seed an order in test setup)
- **US3 (P3)**: Can start after Foundational — depends on Order data from US1 but is
  independently testable (seed a user + orders in test setup)

### Within Each User Story

1. Tests written first, ensure they FAIL
2. Models/entities first, then handlers, then templates
3. Core implementation before integration

### Parallel Opportunities

- T002, T003 can run in parallel
- T004–T010 can run in parallel (within Phase 2)
- Once Foundational complete, US1, US2, US3 can start in parallel
- Tests within each user story marked [P] can run in parallel

---

## Implementation Strategy

### MVP First (US1 Only)

1. Phase 1: Setup → Phase 2: Foundational → Phase 3: US1
2. STOP and validate US1 independently
3. Deploy/demo if ready

### Incremental Delivery

1. Setup + Foundational → Foundation ready
2. Add US1 (guest buys coffee) → Test independently → Deploy/Demo (MVP!)
3. Add US2 (guest order history) → Test independently → Deploy/Demo
4. Add US3 (account registration) → Test independently → Deploy/Demo
