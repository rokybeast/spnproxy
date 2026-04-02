use actix_web::{get, web, HttpRequest, HttpResponse};
use std::sync::Arc;

use crate::errors::AppError;
use crate::middleware::KeyedRateLimiter;
use crate::models::BadgeResponse;
use crate::spotify::SpotifyClient;

fn extract_ip(req: &HttpRequest) -> std::net::IpAddr {
    req.connection_info()
        .realip_remote_addr()
        .and_then(|s| s.parse().ok())
        .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED))
}

#[get("/badge")]
pub async fn badge(
    req: HttpRequest,
    spotify: web::Data<Arc<SpotifyClient>>,
    limiter: web::Data<Arc<KeyedRateLimiter>>,
) -> Result<HttpResponse, AppError> {
    let ip = extract_ip(&req);
    if limiter.check_key(&ip).is_err() {
        return Err(AppError::RateLimited);
    }

    let data = spotify.get_now_playing().await;

    match data {
        Err(_) => Ok(HttpResponse::Ok().json(BadgeResponse {
            schema_version: 1,
            label: "spotify".to_string(),
            message: "error".to_string(),
            color: "red".to_string(),
        })),
        Ok(None) => Ok(HttpResponse::Ok().json(BadgeResponse {
            schema_version: 1,
            label: "spotify".to_string(),
            message: "not playing".to_string(),
            color: "inactive".to_string(),
        })),
        Ok(Some(raw)) => {
            if raw.currently_playing_type.as_deref() == Some("ad") || raw.item.is_none() {
                Ok(HttpResponse::Ok().json(BadgeResponse {
                    schema_version: 1,
                    label: "spotify".to_string(),
                    message: "advertisement".to_string(),
                    color: "yellow".to_string(),
                }))
            } else {
                let item = raw.item.unwrap();
                let artist = item
                    .artists
                    .iter()
                    .map(|a| a.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");

                Ok(HttpResponse::Ok().json(BadgeResponse {
                    schema_version: 1,
                    label: "playing".to_string(),
                    message: format!("{} — {}", item.name, artist),
                    color: "brightgreen".to_string(),
                }))
            }
        }
    }
}
