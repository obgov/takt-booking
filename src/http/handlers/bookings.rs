use crate::{
    bookings::{self, BookingRequest, Operation},
    http::guards::BOOKING_COOKIE,
    models::LoginSession,
};
use laravel::{
    cookie::{Cookie, SameSite},
    prelude::*,
};
use serde_json::json;

/// Сохраняет общий JSON-контракт календаря для чтения и операций из поля op.
pub async fn store(auth: Option<Authenticated<LoginSession>>, req: Request) -> Response {
    let Ok(input) = req.json::<BookingRequest>() else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Проверьте данные запроса"})),
        )
            .into_response();
    };
    let op = input.operation();
    if op == Operation::Login && !laravel::config().app.env.is_local() {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error":"Демонстрационный вход отключён"})),
        )
            .into_response();
    }

    let session = auth.map(|Authenticated(session)| session);
    match bookings::handle(&input, session).await {
        Ok((data, token)) => {
            let response = Json(data).into_response();
            // Обновляем cookie после фиксации сессии. HttpOnly задан настройками Cookie Laravel.
            if let Some(token) = token {
                return response.with_cookie(
                    Cookie::new(BOOKING_COOKIE, token.to_string())
                        .path("/")
                        .same_site(SameSite::Strict),
                );
            }
            if op == Operation::Logout {
                return response.without_cookie(Cookie::new(BOOKING_COOKIE, "").path("/").same_site(SameSite::Strict));
            }
            response
        }
        Err(e) if e.status() == 400 => (StatusCode::BAD_REQUEST, Json(json!({"error":e.to_string()}))).into_response(),
        Err(e) => {
            // Внутренние ошибки передаются обработчику Laravel. Клиенту возвращается общее сообщение.
            laravel::report(e);
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"error":"Сервис временно недоступен"})),
            )
                .into_response()
        }
    }
}
