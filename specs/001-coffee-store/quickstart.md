# Quickstart: Coffee Store MVP

**Purpose**: Validate the feature end-to-end. Confirm the server builds, starts, and
that each user story works independently.

**Prerequisites**:
- Rust stable installed (latest edition)
- Stripe test API keys (set in `.env`)

## Setup

```bash
# Clone and enter the project
git clone <repo-url>
cd axum-web

# Copy environment config
cp .env.example .env
# Edit .env: add STRIPE_SECRET_KEY, STRIPE_PUBLISHABLE_KEY
# native_db path defaults to ./data/store.db (configurable)

# Build and run
cargo build
cargo run
# Server starts at http://localhost:3000
```

## Validation Scenarios

### US1: Guest buys coffee (P1 — MVP)

```bash
# 1. Landing page
curl http://localhost:3000/
# Expected: HTML page with brand intro and "Shop Now" CTA

# 2. Store page — browse products
curl http://localhost:3000/store
# Expected: HTML page with product grid

# 3. Store — view product detail
curl http://localhost:3000/store/{product_id}
# Expected: product details, "Add to Cart" button

# 4. Add item to cart
curl -X POST http://localhost:3000/order/cart/add \
  -d "product_id={id}&quantity=1"
# Expected: HTMX fragment with updated cart badge

# 5. View cart
curl http://localhost:3000/order/cart
# Expected: cart page with items, quantities, total

# 6. Proceed to checkout
curl http://localhost:3000/order/checkout
# Expected: email input form (no password), order summary

# 7. Place order (guest)
curl -X POST http://localhost:3000/order/place \
  -d "email=customer@example.com"
# Expected: redirect to /payment

# 8. Pay (requires Stripe test token)
# Open http://localhost:3000/payment in browser
# Enter test card number 4242 4242 4242 4242
# Expected: redirect to /order/confirmation/{id}

# 9. Confirmation page
curl http://localhost:3000/order/confirmation/{id}
# Expected: thank you page, order reference, "email sent" notice

# 10. Check email
# Expected: receipt sent to customer@example.com within 60 seconds
```

### US2: Guest order history lookup (P2)

```bash
# 1. Go to history page
curl http://localhost:3000/history
# Expected: email input form

# 2. Lookup orders by email
curl -X POST http://localhost:3000/history/lookup \
  -d "email=customer@example.com"
# Expected: redirect to /history?email=customer@example.com
# Shows list of past orders for that email

# 3. View order detail
curl http://localhost:3000/history/{order_id}
# Expected: full order details, status, items
```

### US3: Account registration (P3)

```bash
# 1. Register
curl -X POST http://localhost:3000/account/register \
  -d "name=Customer&email=customer@example.com&password=secret123"
# Expected: redirect to /account (auto-logged in)

# 2. View account
curl http://localhost:3000/account
# Expected: profile info, linked order history

# 3. Logout
curl -X POST http://localhost:3000/account/logout
# Expected: redirect to /

# 4. Login
curl -X POST http://localhost:3000/account/login \
  -d "email=customer@example.com&password=secret123"
# Expected: redirect to /account

# 5. After login — checkout has email pre-filled
curl http://localhost:3000/order/checkout
# Expected: checkout page with email already filled in
```

## Testing

```bash
# Run full test suite
cargo test

# Run specific test module
cargo test --test integration store_test

# Run with output
cargo test -- --nocapture
```

## Expected Test Coverage

| Area | Type | Count |
|------|------|-------|
| Page handler integration tests | `tests/integration/` | 6 files (one per page) |
| Domain model unit tests | `tests/unit/` | 2 files (models, db) |
| Each test uses native_db temp instance | — | — |

## Expected Outcomes

- Server builds via `cargo build` with no errors
- `cargo clippy` passes with no warnings
- `cargo test` passes for full suite
- Guest checkout works without account creation (US1)
- Order history accessible via email lookup (US2)
- Optional account creation links to existing guest orders (US3)
- Cached cart survives browser restart (FR-013, FR-015, FR-016)
