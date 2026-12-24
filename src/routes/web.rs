use crate::http::handlers::calendar;
use laravel::prelude::*;

// Один экран Inertia обслуживает все входные URL. Кабинет и календарь выбирает Vue по пути.
pub fn routes(route: &mut Router) {
    route.get("/", calendar::show);
    route.get("/admin", calendar::show);
    route.get("/client", calendar::show);
    route.get("/c/{id}", calendar::show);
}
