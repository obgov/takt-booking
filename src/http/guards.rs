use crate::models::LoginSession;
use laravel::{auth::RequestGuard, container::singleton, prelude::*, str::Uuid};

pub(crate) const BOOKING_COOKIE: &str = "takt";

/// Восстанавливает роль из действующей локальной сессии по токену cookie.
#[singleton]
pub struct BookingGuard;

impl RequestGuard for BookingGuard {
    type User = LoginSession;
    async fn user(&self, req: &mut Request) -> laravel::Result<Option<LoginSession>> {
        // Ранее выданные демо-сессии тоже недействительны за пределами local.
        if !laravel::config().app.env.is_local() {
            return Ok(None);
        }
        let Some(token) = req.cookie(BOOKING_COOKIE).and_then(|v| v.parse::<Uuid>().ok()) else {
            return Ok(None);
        };
        LoginSession::query()
            .filter(LoginSession::token.eq(token) & LoginSession::expires.gt(laravel::now().timestamp()))
            .first()
            .await
    }
}
