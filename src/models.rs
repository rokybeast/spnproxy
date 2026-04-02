use serde::Serialize;

#[derive(Serialize)]
pub struct NowPlayingResponse {
    pub is_playing: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currently_playing_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<SpotifyItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<serde_json::Value>,
}

#[derive(Serialize, serde::Deserialize, Clone)]
pub struct SpotifyItem {
    pub name: String,
    #[serde(default)]
    pub artists: Vec<SpotifyArtist>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<SpotifyAlbum>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_urls: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

#[derive(Serialize, serde::Deserialize, Clone)]
pub struct SpotifyArtist {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_urls: Option<serde_json::Value>,
}

#[derive(Serialize, serde::Deserialize, Clone)]
pub struct SpotifyAlbum {
    pub name: String,
    #[serde(default)]
    pub images: Vec<SpotifyImage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_urls: Option<serde_json::Value>,
}

#[derive(Serialize, serde::Deserialize, Clone)]
pub struct SpotifyImage {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
}

#[derive(Serialize)]
pub struct BadgeResponse {
    #[serde(rename = "schemaVersion")]
    pub schema_version: u8,
    pub label: String,
    pub message: String,
    pub color: String,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

#[derive(serde::Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub expires_in: u64,
}

#[derive(serde::Deserialize)]
pub struct SpotifyNowPlayingRaw {
    pub is_playing: bool,
    pub currently_playing_type: Option<String>,
    pub progress_ms: Option<u64>,
    pub item: Option<SpotifyItem>,
    pub context: Option<serde_json::Value>,
}
