use native_db::Database;
use native_db::{DatabaseBuilder, DatabaseR};
use std::sync::Arc;

use super::models::{Cart, Order, Product, Session, User};

pub fn build_database(path: &str) -> Database<'static> {
    let models = native_db::define_models!([Product, Cart, Order, User, Session]);
    DatabaseBuilder::new()
        .create(models)
        .expect("Failed to create database")
}

pub type Db = Arc<Database<'static>>;

pub fn db_pool(path: &str) -> Db {
    Arc::new(build_database(path))
}
