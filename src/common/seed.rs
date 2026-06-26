use super::db::Db;
use super::models::Product;

pub fn seed_products(db: &Db) {
    let rw = db.rw_transaction().expect("Failed to create rw transaction");

    let scan = rw.scan().primary();
    let existing: Vec<Product> = match scan {
        Ok(s) => s.all().unwrap().collect(),
        Err(_) => Vec::new(),
    };

    if !existing.is_empty() {
        return;
    }

    let products = vec![
        Product::new(
            "Ethiopian Yirgacheffe".into(),
            "Bright, floral, and complex with notes of bergamot and honey.".into(),
            1899,
            "single-origin".into(),
            None,
        ),
        Product::new(
            "Colombian Supremo".into(),
            "Smooth, well-balanced with caramel sweetness and a nutty finish.".into(),
            1599,
            "single-origin".into(),
            None,
        ),
        Product::new(
            "Sumatra Mandheling".into(),
            "Full-bodied, earthy, and bold with dark chocolate undertones.".into(),
            1799,
            "single-origin".into(),
            None,
        ),
        Product::new(
            "Breakfast Blend".into(),
            "A classic medium roast — smooth, bright, and approachable.".into(),
            1399,
            "blend".into(),
            None,
        ),
        Product::new(
            "Espresso Roast".into(),
            "Dark, rich, and intense with a thick crema — perfect for espresso.".into(),
            1699,
            "blend".into(),
            None,
        ),
        Product::new(
            "Decaf House Blend".into(),
            "All the flavor, none of the caffeine. Smooth and mellow.".into(),
            1499,
            "blend".into(),
            None,
        ),
        Product::new(
            "Ceramic Pour-Over Set".into(),
            "Hand-crafted ceramic dripper with reusable mesh filter.".into(),
            3499,
            "equipment".into(),
            None,
        ),
        Product::new(
            "French Press - 34oz".into(),
            "Double-wall stainless steel french press — keeps coffee hot for hours.".into(),
            4499,
            "equipment".into(),
            None,
        ),
    ];

    for product in products {
        rw.insert(product).expect("Failed to seed product");
    }

    rw.commit().expect("Failed to seed database");
    tracing::info!("Seeded {} products", 8);
}
