use actix_web::{HttpResponse, ResponseError};
use std::fmt;

use crate::models::ErrorResponse;

#[derive(Debug)]
pub enum AppError {
    SpotifyAuth(String),
    SpotifyApi(String),
    RateLimited,
    #[allow(dead_code)]
    Internal(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SpotifyAuth(msg) => write!(f, "Spotify auth error: {msg}"),
            Self::SpotifyApi(msg) => write!(f, "Spotify API error: {msg}"),
            Self::RateLimited => write!(f, "Rate limit exceeded"),
            Self::Internal(msg) => write!(f, "Internal error: {msg}"),
        }
    }
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        let (status, message) = match self {
            Self::SpotifyAuth(_) => (
                actix_web::http::StatusCode::BAD_GATEWAY,
                "Failed to authenticate with Spotify",
            ),
            Self::SpotifyApi(_) => (
                actix_web::http::StatusCode::BAD_GATEWAY,
                "Failed to fetch data from Spotify",
            ),
            Self::RateLimited => (
                actix_web::http::StatusCode::TOO_MANY_REQUESTS,
                "Rate limit exceeded, try again later",
            ),
            Self::Internal(_) => (
                actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error",
            ),
        };

        tracing::error!("{self}");

        HttpResponse::build(status).json(ErrorResponse {
            error: message.to_string(),
        })
    }
}
