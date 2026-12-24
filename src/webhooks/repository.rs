use crate::models::{WebhookEvent, WebhookOutbox};
use laravel::db::{self, values};
use serde_json::Value;

const BATCH_SIZE: u64 = 100;

/// Атомарно снимает ID с очереди перед единственной попыткой POST.
pub async fn take() -> laravel::Result<(Vec<(i32, Value)>, bool)> {
    db::transaction(async |_| {
        let ids: Vec<i32> = WebhookOutbox::query()
            .order_by(WebhookOutbox::id.asc())
            .limit(BATCH_SIZE)
            .lock_for_update()
            .pluck(WebhookOutbox::id)
            .await?;
        if ids.is_empty() {
            return Ok((Vec::new(), false));
        }

        let more = ids.len() == BATCH_SIZE as usize;
        WebhookOutbox::query()
            .filter(WebhookOutbox::id.is_in(&ids))
            .delete()
            .await?;
        let events = WebhookEvent::query()
            .filter(WebhookEvent::id.is_in(ids) & WebhookEvent::confirmed.eq(false))
            .get()
            .await?;

        Ok((
            events.into_iter().map(|event| (event.id, event.payload)).collect(),
            more,
        ))
    })
    .await
}

/// Сохраняет событие и ID для доставки в транзакции создания брони.
pub async fn enqueue(id: i32, payload: Value) -> laravel::Result<()> {
    db::table("events").insert(values! { id:id,payload:payload }).await?;
    db::table("webhook_outbox").insert(values! { id:id }).await?;
    crate::events::BookingCreated { id }.dispatch().await
}

pub async fn mark_sent(ids: &[i32]) -> laravel::Result<()> {
    WebhookEvent::query()
        .filter(WebhookEvent::id.is_in(ids.to_vec()))
        .update()
        .sent(true)
        .await?;
    Ok(())
}

/// Возвращает также события, для которых POST не состоялся или завершился ошибкой.
pub async fn unconfirmed(after: i32) -> laravel::Result<Vec<Value>> {
    let events = WebhookEvent::query()
        .filter(WebhookEvent::confirmed.eq(false) & WebhookEvent::id.gt(after))
        .order_by(WebhookEvent::id.asc())
        .limit(100)
        .get()
        .await?;
    Ok(events.into_iter().map(|event| event.payload).collect())
}

/// Подтверждение независимо от исхода POST. Повторный вызов безопасен.
pub async fn confirm(ids: &[i32]) -> laravel::Result<()> {
    WebhookEvent::query()
        .filter(WebhookEvent::id.is_in(ids.to_vec()) & WebhookEvent::confirmed.eq(false))
        .update()
        .confirmed(true)
        .await?;
    Ok(())
}
