use app::AppState;
use axum::response::Html;
use axum::{routing::get, Router};

pub fn routes() -> Router<AppState> {
    Router::new().route("/", get(landing_page))
}

async fn landing_page() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Brew & Bean Coffee</title>
    <link rel="stylesheet" href="/assets/css/style.css">
    <script src="https://unpkg.com/htmx.org@2.0.4" defer></script>
</head>
<body>
    <header class="header">
        <nav class="container nav">
            <a href="/" class="logo">Brew & Bean</a>
            <div class="nav-links">
                <a href="/store">Store</a>
                <a href="/order/cart">Cart</a>
                <a href="/history">History</a>
                <a href="/account">Account</a>
            </div>
        </nav>
    </header>
    <main>
        <section class="hero">
            <div class="container">
                <h1>Fresh Coffee, Delivered</h1>
                <p>Single-origin beans roasted to perfection. Order now and taste the difference.</p>
                <a href="/store" class="btn btn-primary">Shop Now</a>
            </div>
        </section>
        <section class="features container">
            <div class="feature-card">
                <h3>Single Origin</h3>
                <p>Ethically sourced beans from the world's best growing regions.</p>
            </div>
            <div class="feature-card">
                <h3>Roasted Fresh</h3>
                <p>Every order is roasted within 48 hours of shipping.</p>
            </div>
            <div class="feature-card">
                <h3>Free Shipping</h3>
                <p>On orders over $25. No account needed to order.</p>
            </div>
        </section>
    </main>
</body>
</html>"#,
    )
}
