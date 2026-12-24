mod handle_inertia_requests;
use crate::config::services::Webhooks;
pub use handle_inertia_requests::HandleInertiaRequests;
use laravel::{
    http::{Next, middleware},
    prelude::*,
};

/// При отсутствии настроенного токена закрывает оба маршрута внешней интеграции.
#[middleware]
pub async fn webhook_access(req: Request, next: Next) -> Response {
    let config = laravel::config();
    let hooks = config.section::<Webhooks>();
    if hooks.token.as_deref().is_none_or(str::is_empty) || req.bearer_token() != hooks.token.as_deref() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    next.run(req).await
}
