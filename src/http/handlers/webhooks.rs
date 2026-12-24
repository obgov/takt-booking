use crate::webhooks::repository;
use laravel::prelude::*;
use serde_json::json;

#[laravel::query]
pub struct Cursor {
    // Проверяем число явно, чтобы ошибочный курсор дал 400 вместо первой страницы.
    after: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct Confirmation {
    #[validate(min_items(1), max_items(100), each(min_value(1)))]
    ids: Vec<i32>,
}

// Чтение не меняет статус. Одно событие может прийти и через POST, и через GET.
// Получатель должен исключать дубли по полю id в теле события.
pub(crate) async fn unconfirmed(Query(cursor): Query<Cursor>) -> Response {
    let Ok(after) = cursor.after.as_deref().unwrap_or("0").parse::<i32>() else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if after < 0 {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match repository::unconfirmed(after).await {
        Ok(events) => {
            // Полная страница может иметь продолжение. Курсор указывает на последний выданный ID.
            let next = if events.len() == 100 {
                events.last().map(|e| &e["id"])
            } else {
                None
            };
            let mut response = Json(json!({"events":events,"next_after":next})).into_response();
            // Следующее чтение должно учитывать подтверждения после предыдущего ответа.
            response
                .headers_mut()
                .insert("cache-control", "no-store".parse().unwrap());
            response
        }
        Err(error) => {
            laravel::report(error);
            StatusCode::SERVICE_UNAVAILABLE.into_response()
        }
    }
}

// Получатель подтверждает только обработанные ID. Повторное подтверждение идемпотентно.
pub(crate) async fn confirm(req: Request) -> StatusCode {
    let Ok(form) = req.validate::<Confirmation>().await else {
        return StatusCode::BAD_REQUEST;
    };
    match repository::confirm(&form.ids).await {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(error) => {
            laravel::report(error);
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}
