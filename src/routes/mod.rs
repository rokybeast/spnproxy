pub mod badge;
pub mod health;
pub mod now_playing;

use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(now_playing::now_playing)
        .service(badge::badge)
        .service(health::health);
}
