use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub api_key: String,
    pub host: String,
    pub port: u16,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let api_key = env::var("API_KEY").expect("API_KEY must be set in environment");
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse::<u16>()
            .expect("PORT must be a valid u16");

        Self { api_key, host, port }
    }
}
