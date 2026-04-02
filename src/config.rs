use std::env;

pub struct Config {
    pub client_id: String,
    pub client_secret: String,
    pub refresh_token: String,
    pub allowed_origins: Vec<String>,
    pub port: u16,
    pub rate_limit_rpm: u32,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            client_id: env::var("SPOTIFY_CLIENT_ID").expect("SPOTIFY_CLIENT_ID must be set"),
            client_secret: env::var("SPOTIFY_CLIENT_SECRET")
                .expect("SPOTIFY_CLIENT_SECRET must be set"),
            refresh_token: env::var("SPOTIFY_REFRESH_TOKEN")
                .expect("SPOTIFY_REFRESH_TOKEN must be set"),
            allowed_origins: env::var("ALLOWED_ORIGINS")
                .unwrap_or_default()
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            port: env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .expect("PORT must be a valid u16"),
            rate_limit_rpm: env::var("RATE_LIMIT_RPM")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .expect("RATE_LIMIT_RPM must be a valid u32"),
        }
    }
}
