# Route Contracts: Coffee Store MVP

**Type**: Server-rendered HTML web application with HTMX partial responses.
All routes return HTML (full page) or HTML fragments (HTMX). Form submissions use
POST with redirect-on-success pattern.

## Page Routes

### Landing

| | |
|---|---|
| **Route** | `GET /` |
| **Response** | Full HTML page — brand intro, featured products, call-to-action |
| **Auth** | None |

### Store

| | |
|---|---|
| **Route** | `GET /store` |
| **Query** | `?category=` (optional filter), `?q=` (optional search) |
| **Response** | Full HTML page — product grid with filters |
| **Auth** | None |

### Store — Product Detail

| | |
|---|---|
| **Route** | `GET /store/{product_id}` |
| **Response** | Full HTML page — product details, add-to-cart button |
| **Auth** | None |

### Order — Cart

| | |
|---|---|
| **Route** | `GET /order/cart` |
| **Response** | Full HTML page — cart contents, item quantities, total, proceed button |
| **Auth** | None |

### Order — Checkout

| | |
|---|---|
| **Route** | `GET /order/checkout` |
| **Response** | Full HTML page — email input (if not logged in), order summary |
| **Auth** | None (guest) or logged-in (email pre-filled) |

### Payment

| | |
|---|---|
| **Route** | `GET /payment` |
| **Response** | Full HTML page — Stripe payment form, amount summary |
| **Auth** | Session (cart must exist) |

### History

| | |
|---|---|
| **Route** | `GET /history` |
| **Response** | Full HTML page — email input form (guest) or order list (logged in) |
| **Auth** | None (guest) or logged-in |

### History — Order Detail

| | |
|---|---|
| **Route** | `GET /history/{order_id}` |
| **Response** | Full HTML page — order line items, status, shipping info |
| **Auth** | None (email match) or logged-in |

### Account (Registered Users)

| | |
|---|---|
| **Route** | `GET /account` |
| **Response** | Full HTML page — profile edit form, linked orders |
| **Auth** | Required (redirect to login if not authenticated) |

### Account — Register

| | |
|---|---|
| **Route** | `GET /account/register` |
| **Response** | Full HTML page — registration form (name, email, password) |
| **Auth** | None (but redirect if already logged in) |

### Account — Login

| | |
|---|---|
| **Route** | `GET /account/login` |
| **Response** | Full HTML page — login form (email, password) |
| **Auth** | None |

## Action Routes (POST)

### Cart — Add Item

| | |
|---|---|
| **Route** | `POST /order/cart/add` |
| **Body** | `product_id`, `quantity` (form-encoded) |
| **Response** | HTMX fragment — updated cart badge/icon |
| **Auth** | None |
| **Redirect** | No — HTMX swap |

### Cart — Update Item

| | |
|---|---|
| **Route** | `POST /order/cart/update` |
| **Body** | `product_id`, `quantity` (form-encoded) |
| **Response** | HTMX fragment — updated cart line item |
| **Auth** | None |
| **Redirect** | No — HTMX swap |

### Cart — Remove Item

| | |
|---|---|
| **Route** | `POST /order/cart/remove` |
| **Body** | `product_id` (form-encoded) |
| **Response** | HTMX fragment — updated cart contents |
| **Auth** | None |
| **Redirect** | No — HTMX swap |

### Order — Place

| | |
|---|---|
| **Route** | `POST /order/place` |
| **Body** | `email` (form-encoded, required if guest) |
| **Response** | Redirect to `/payment` |
| **Auth** | None (guest) or logged-in |

### Payment — Confirm

| | |
|---|---|
| **Route** | `POST /payment/confirm` |
| **Body** | `stripe_payment_intent_id` (form-encoded) |
| **Response** | Redirect to `/order/confirmation/{order_id}` |
| **Auth** | Session |

### Order — Confirmation

| | |
|---|---|
| **Route** | `GET /order/confirmation/{order_id}` |
| **Response** | Full HTML page — thank you, order reference, email sent notice |
| **Auth** | Session (same session that placed the order) |

### History — Lookup by Email

| | |
|---|---|
| **Route** | `POST /history/lookup` |
| **Body** | `email` (form-encoded) |
| **Response** | Redirect to `/history?email={email}` (shows filtered results) |
| **Auth** | None |

### Account — Register Submit

| | |
|---|---|
| **Route** | `POST /account/register` |
| **Body** | `name`, `email`, `password` (form-encoded) |
| **Response** | Redirect to `/account` (auto-logged in) |
| **Auth** | None |

### Account — Login Submit

| | |
|---|---|
| **Route** | `POST /account/login` |
| **Body** | `email`, `password` (form-encoded) |
| **Response** | Redirect to `/account` |
| **Auth** | None |

### Account — Logout

| | |
|---|---|
| **Route** | `POST /account/logout` |
| **Body** | None |
| **Response** | Redirect to `/` |
| **Auth** | Required |

### Account — Update Profile

| | |
|---|---|
| **Route** | `POST /account/update` |
| **Body** | `name` (form-encoded) |
| **Response** | Redirect to `/account` |
| **Auth** | Required |
