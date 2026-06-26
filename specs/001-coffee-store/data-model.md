# Data Model: Coffee Store MVP

## Overview

All entities are Rust structs with `Serialize`, `Deserialize`, and `native_db::Model`
derives. Stored in a single embedded native_db instance. Each model has a unique key
used for lookup.

## Entities

### Product

```rust
struct Product {
    id: String,              // UUID or slug, unique key
    name: String,            // Display name (e.g., "Ethiopian Yirgacheffe")
    description: String,     // Product description
    price_cents: u32,        // Price in cents (integer, avoids float issues)
    currency: String,        // ISO 4217, e.g. "USD"
    image_url: Option<String>, // Product image
    category: String,        // e.g. "single-origin", "blend", "equipment"
    available: bool,         // Whether currently in stock
    stock_count: u32,        // Available quantity (0 = out of stock)
    created_at: i64,         // Unix timestamp
    updated_at: i64,         // Unix timestamp
}
```

**Key**: `id`

**Validation**:
- `name` non-empty, max 200 chars
- `price_cents` > 0
- `currency` 3-letter ISO code
- `category` from predefined set
- `stock_count` >= 0

---

### CartItem

```rust
struct CartItem {
    product_id: String,      // References Product.id
    quantity: u32,           // Quantity requested
    unit_price_cents: u32,   // Price at time of adding to cart (for re-validation)
}
```

**Validation**:
- `quantity` >= 1
- `unit_price_cents` > 0

---

### Cart

```rust
struct Cart {
    session_token: String,   // Unique visitor token, key
    items: Vec<CartItem>,    // Items in cart
    created_at: i64,         // Unix timestamp
    updated_at: i64,         // Unix timestamp
    expires_at: i64,         // TTL — cart purged after this timestamp
}
```

**Key**: `session_token`

**State transitions**:
- `CREATED` → `ABANDONED` (expired TTL) → purged
- `CREATED` → (checkout started) → items converted to Order → cart purged

**Validation**:
- `session_token` non-empty
- `items` non-empty for active cart
- `expires_at` > `created_at`

---

### Order

```rust
struct Order {
    id: String,              // UUID or order reference, unique key
    email: String,           // Customer email (for receipt & guest lookup)
    items: Vec<OrderItem>,   // Snapshot of items at purchase time
    total_cents: u32,        // Total in cents
    currency: String,        // ISO 4217
    status: OrderStatus,     // Current order status
    payment_id: Option<String>, // Stripe payment intent ID
    customer_id: Option<String>, // Optional link to registered User
    created_at: i64,         // Unix timestamp
    updated_at: i64,         // Unix timestamp
}

enum OrderStatus {
    Received,    // Payment confirmed, order placed
    Roasting,    // Coffee being prepared
    Shipped,     // Dispatched
    Delivered,   // Completed
    Cancelled,   // Cancelled (before shipping)
}
```

**Key**: `id`

**Secondary index**: `email` (for guest order lookup)

**State transitions**:
- `Received` → `Roasting` → `Shipped` → `Delivered`
- `Received` → `Cancelled`
- `Roasting` → `Cancelled`

**Validation**:
- `email` must be valid email format
- `items` non-empty
- `total_cents` > 0
- `status` transitions must follow state machine above

---

### OrderItem

```rust
struct OrderItem {
    product_id: String,      // References Product.id (at time of order)
    product_name: String,    // Snapshot of name at purchase time
    quantity: u32,
    unit_price_cents: u32,
}
```

---

### User (Registered Account)

```rust
struct User {
    email: String,           // Unique key, same as guest email
    name: String,            // Display name
    password_hash: String,   // Argon2 hash
    created_at: i64,
    updated_at: i64,
    last_login_at: Option<i64>,
}
```

**Key**: `email`

**Validation**:
- `email` valid format, unique
- `name` non-empty, max 100 chars
- `password_hash` non-empty

---

### Session

```rust
struct Session {
    id: String,              // Session ID (from tower-sessions)
    data: String,            // Serialized session data (JSON)
    expires_at: i64,         // Expiry timestamp
}
```

**Key**: `id`

---

## Relationships

```
Cart (session_token)
  └── CartItem (product_id) ──────► Product (id)

Order (id)
  ├── OrderItem (product_id) ────► Product (id)
  └── email ──────────────────────► User (email) [optional]

User (email)
  └── Order (email) ── one-to-many
```

## Entity Lifecycle

1. **Product**: Seeded at startup / via initial migration. Updated rarely (admin out of
   scope for MVP).
2. **Cart**: Created on first add-to-cart with a visitor session token. Persisted until
   checkout completion or TTL expiry. Purged automatically after TTL.
3. **Order**: Created on successful payment. Immutable after creation (status updates
   only). Linked to guest email for history lookup.
4. **User**: Created on optional registration. Links to existing orders by matching
   email.
5. **Session**: Managed by tower-sessions lifecycle. TTL extends on activity.
