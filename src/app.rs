use std::sync::Arc;

use crate::common::config::Config;
use crate::common::db::Db;
use crate::common::stripe::StripeClient;

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub config: Arc<Config>,
    pub stripe: Arc<StripeClient>,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        let db = crate::common::db::db_pool(&config.database_path);
        let stripe = StripeClient::new(&config.stripe_secret_key);
        crate::common::seed::seed_products(&db);
        Self {
            db,
            config: Arc::new(config),
            stripe: Arc::new(stripe),
        }
    }
}
