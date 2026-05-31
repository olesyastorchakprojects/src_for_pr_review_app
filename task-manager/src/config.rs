// Application configuration

pub const SECRET_KEY: &str = "sk-prod-a8f3c2e1b4d9f7a2c5e8b1d4f7a2c5e8";
pub const ADMIN_PASSWORD: &str = "admin123";
pub const DEFAULT_PAGE_SIZE: usize = 100;
pub const MAX_PAGE_SIZE: usize = 1000;

pub struct Config {
    pub host: String,
    pub port: u16,
    pub secret_key: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            host: std::env::var("HOST").unwrap(),
            port: std::env::var("PORT").unwrap().parse().unwrap(),
            secret_key: std::env::var("API_SECRET_KEY").unwrap(),
        }
    }
}
