use actix_web::{get, web, HttpRequest, HttpResponse};
use std::sync::Arc;

use crate::errors::AppError;
use crate::middleware::KeyedRateLimiter;
use crate::models::NowPlayingResponse;
use crate::spotify::SpotifyClient;

fn extract_ip(req: &HttpRequest) -> std::net::IpAddr {
    req.connection_info()
        .realip_remote_addr()
        .and_then(|s| s.parse().ok())
        .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED))
}

#[get("/nowplaying")]
pub async fn now_playing(
    req: HttpRequest,
    spotify: web::Data<Arc<SpotifyClient>>,
    limiter: web::Data<Arc<KeyedRateLimiter>>,
) -> Result<HttpResponse, AppError> {
    let ip = extract_ip(&req);
    if limiter.check_key(&ip).is_err() {
        return Err(AppError::RateLimited);
    }

    let data = spotify.get_now_playing().await?;

    match data {
        None => Ok(HttpResponse::Ok().json(NowPlayingResponse {
            is_playing: false,
            currently_playing_type: Some("none".to_string()),
            progress_ms: None,
            duration_ms: None,
            item: None,
            context: None,
        })),
        Some(raw) => {
            if raw.currently_playing_type.as_deref() == Some("ad") || raw.item.is_none() {
                Ok(HttpResponse::Ok().json(NowPlayingResponse {
                    is_playing: true,
                    currently_playing_type: Some("ad".to_string()),
                    progress_ms: raw.progress_ms.or(Some(0)),
                    duration_ms: Some(30000),
                    item: None,
                    context: raw.context,
                }))
            } else {
                Ok(HttpResponse::Ok().json(NowPlayingResponse {
                    is_playing: raw.is_playing,
                    currently_playing_type: raw.currently_playing_type,
                    progress_ms: raw.progress_ms,
                    duration_ms: raw.item.as_ref().and_then(|i| i.duration_ms),
                    item: raw.item,
                    context: raw.context,
                }))
            }
        }
    }
}
