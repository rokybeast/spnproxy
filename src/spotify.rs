use base64::Engine;
use chrono::{DateTime, Utc};
use tokio::sync::RwLock;

use crate::config::Config;
use crate::errors::AppError;
use crate::models::{SpotifyNowPlayingRaw, TokenResponse};

struct CachedToken {
    access_token: String,
    expires_at: DateTime<Utc>,
}

pub struct SpotifyClient {
    http: reqwest::Client,
    client_id: String,
    client_secret: String,
    refresh_token: String,
    token_cache: RwLock<Option<CachedToken>>,
}

impl SpotifyClient {
    pub fn new(config: &Config) -> Self {
        Self {
            http: reqwest::Client::new(),
            client_id: config.client_id.clone(),
            client_secret: config.client_secret.clone(),
            refresh_token: config.refresh_token.clone(),
            token_cache: RwLock::new(None),
        }
    }

    async fn refresh_access_token(&self) -> Result<String, AppError> {
        let credentials = format!("{}:{}", self.client_id, self.client_secret);
        let encoded = base64::engine::general_purpose::STANDARD.encode(credentials);

        let res = self
            .http
            .post("https://accounts.spotify.com/api/token")
            .header("Authorization", format!("Basic {encoded}"))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(format!(
                "grant_type=refresh_token&refresh_token={}",
                self.refresh_token
            ))
            .send()
            .await
            .map_err(|e| AppError::SpotifyAuth(e.to_string()))?;

        if !res.status().is_success() {
            return Err(AppError::SpotifyAuth(format!(
                "Token refresh returned {}",
                res.status()
            )));
        }

        let token_data: TokenResponse = res
            .json()
            .await
            .map_err(|e| AppError::SpotifyAuth(e.to_string()))?;

        let expires_at = Utc::now() + chrono::Duration::seconds(token_data.expires_in as i64 - 60);

        let access_token = token_data.access_token.clone();

        let mut cache = self.token_cache.write().await;
        *cache = Some(CachedToken {
            access_token: token_data.access_token,
            expires_at,
        });

        Ok(access_token)
    }

    pub async fn get_access_token(&self) -> Result<String, AppError> {
        {
            let cache = self.token_cache.read().await;
            if let Some(ref cached) = *cache {
                if cached.expires_at > Utc::now() {
                    return Ok(cached.access_token.clone());
                }
            }
        }
        self.refresh_access_token().await
    }

    pub async fn get_now_playing(&self) -> Result<Option<SpotifyNowPlayingRaw>, AppError> {
        let token = self.get_access_token().await?;

        let res = self
            .http
            .get("https://api.spotify.com/v1/me/player/currently-playing")
            .header("Authorization", format!("Bearer {token}"))
            .send()
            .await
            .map_err(|e| AppError::SpotifyApi(e.to_string()))?;

        if res.status().as_u16() == 204 || res.status().as_u16() > 400 {
            return Ok(None);
        }

        let data: SpotifyNowPlayingRaw = res
            .json()
            .await
            .map_err(|e| AppError::SpotifyApi(e.to_string()))?;

        Ok(Some(data))
    }
}
