use chrono::Utc;
use native_db::*;
use native_model::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug)]
#[native_model(id = 1, version = 1)]
#[native_db]
pub struct Product {
    #[native_db::primary_key]
    pub id: String,
    pub name: String,
    pub description: String,
    pub price_cents: u32,
    pub currency: String,
    pub image_url: Option<String>,
    pub category: String,
    pub available: bool,
    pub stock_count: u32,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Product {
    pub fn new(
        name: String,
        description: String,
        price_cents: u32,
        category: String,
        image_url: Option<String>,
    ) -> Self {
        let now = Utc::now().timestamp();
        Self {
            id: Uuid::new_v4().to_string(),
            name,
            description,
            price_cents,
            currency: "USD".into(),
            image_url,
            category,
            available: true,
            stock_count: 100,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CartItem {
    pub product_id: String,
    pub product_name: String,
    pub quantity: u32,
    pub unit_price_cents: u32,
}

#[derive(Serialize, Deserialize, Debug)]
#[native_model(id = 3, version = 1)]
#[native_db]
pub struct Cart {
    #[native_db::primary_key]
    pub session_token: String,
    pub items: Vec<CartItem>,
    pub created_at: i64,
    pub updated_at: i64,
    pub expires_at: i64,
}

impl Cart {
    pub fn new(session_token: String) -> Self {
        let now = Utc::now().timestamp();
        Self {
            session_token,
            items: Vec::new(),
            created_at: now,
            updated_at: now,
            expires_at: now + 30 * 24 * 3600,
        }
    }

    pub fn total_cents(&self) -> u32 {
        self.items
            .iter()
            .map(|i| i.unit_price_cents * i.quantity)
            .sum()
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum OrderStatus {
    Received,
    Roasting,
    Shipped,
    Delivered,
    Cancelled,
}

#[derive(Serialize, Deserialize, Debug)]
#[native_model(id = 4, version = 1)]
#[native_db]
pub struct OrderItem {
    pub product_id: String,
    pub product_name: String,
    pub quantity: u32,
    pub unit_price_cents: u32,
}

#[derive(Serialize, Deserialize, Debug)]
#[native_model(id = 5, version = 1)]
#[native_db]
pub struct Order {
    #[native_db::primary_key]
    pub id: String,
    pub email: String,
    pub items: Vec<OrderItem>,
    pub total_cents: u32,
    pub currency: String,
    pub status: OrderStatus,
    pub payment_id: Option<String>,
    pub customer_id: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Order {
    pub fn new(email: String, items: Vec<OrderItem>, total_cents: u32) -> Self {
        let now = Utc::now().timestamp();
        Self {
            id: Uuid::new_v4().to_string(),
            email,
            items,
            total_cents,
            currency: "USD".into(),
            status: OrderStatus::Received,
            payment_id: None,
            customer_id: None,
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[native_model(id = 6, version = 1)]
#[native_db]
pub struct User {
    #[native_db::primary_key]
    pub email: String,
    pub name: String,
    pub password_hash: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_login_at: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug)]
#[native_model(id = 7, version = 1)]
#[native_db]
pub struct Session {
    #[native_db::primary_key]
    pub id: String,
    pub data: String,
    pub expires_at: i64,
}
