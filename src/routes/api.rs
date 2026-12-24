use crate::http::{
    guards::BookingGuard,
    handlers::{bookings, demo, webhooks},
    middleware,
};
use laravel::{auth::Authenticate, prelude::*};
use serde_json::json;

pub fn routes(route: &mut Router, demo: bool) {
    // Гость может читать календарь. Операции записи проверяют роль в доменном коде.
    route
        .post("/booking", bookings::store)
        .middleware(Authenticate::via::<BookingGuard>().optional());
    route.middleware(middleware::webhook_access).group(|route| {
        route.get("/webhooks/unconfirmed", webhooks::unconfirmed);
        route.post("/webhooks/confirm", webhooks::confirm);
    });
    if demo {
        route.post("/demo", demo::receiver);
    }
    route.get("/version", async || Json(json!({"laravel":laravel::VERSION})));
}
