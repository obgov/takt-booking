use crate::{models::WebhookEvent, webhooks::repository};
use laravel::{
    db::{self, values},
    prelude::*,
};
use serde_json::Value;

/// Имитирует внешний приёмник и подтверждает ровно то событие, которое сохранило приложение.
pub(crate) async fn receiver(req: Request) -> StatusCode {
    let Ok(payload) = req.json::<Value>() else {
        return StatusCode::BAD_REQUEST;
    };
    let Ok(id) = serde_json::from_value::<i32>(payload["id"].clone()) else {
        return StatusCode::BAD_REQUEST;
    };
    match db::transaction(async |_| {
        let event = WebhookEvent::find(id).await?.or_abort(400)?;
        if event.payload != payload {
            return Err(laravel::abort_with(400, "Неизвестное событие"));
        }
        // Сохранение и подтверждение атомарны. Повторная доставка того же ID безопасна.
        db::table("received")
            .insert_or_ignore([values! {id:id,payload:payload}])
            .await?;
        repository::confirm(&[id]).await
    })
    .await
    {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(e) => e.status(),
    }
}
