use crate::models::{OutboxStatus, WebhookEvent, WebhookOutbox};
use laravel::db::{self, values};
use serde_json::Value;

const BATCH_SIZE: u64 = 100;

pub struct Batch {
    pub ids: Vec<i32>,
    pub events: Vec<(i32, Value)>,
}

impl Batch {
    pub fn may_have_more(&self) -> bool {
        self.ids.len() == BATCH_SIZE as usize
    }
}

/// Закрепляет записи за воркером до единственной попытки POST.
pub async fn claim() -> laravel::Result<Batch> {
    db::transaction(async |_| {
        let ids: Vec<i32> = WebhookOutbox::query()
            .filter(WebhookOutbox::status.eq(OutboxStatus::Pending))
            .order_by(WebhookOutbox::id.asc())
            .limit(BATCH_SIZE)
            .skip_locked()
            .pluck(WebhookOutbox::id)
            .await?;
        if ids.is_empty() {
            return Ok(Batch {
                ids,
                events: Vec::new(),
            });
        }

        WebhookOutbox::query()
            .filter(WebhookOutbox::id.is_in(&ids) & WebhookOutbox::status.eq(OutboxStatus::Pending))
            .update()
            .status(OutboxStatus::InProgress)
            .await?;
        let events = WebhookEvent::query()
            .filter(WebhookEvent::id.is_in(&ids) & WebhookEvent::confirmed.eq(false))
            .get()
            .await?
            .into_iter()
            .map(|event| (event.id, event.payload))
            .collect();

        Ok(Batch { ids, events })
    })
    .await
}

/// Сохраняет событие и ID для доставки в транзакции создания брони.
pub async fn enqueue(id: i32, payload: Value) -> laravel::Result<()> {
    db::table("events").insert(values! { id:id,payload:payload }).await?;
    db::table("webhook_outbox").insert(values! { id:id }).await?;
    crate::events::BookingCreated { id }.dispatch().await
}

pub async fn finish(ids: &[i32], sent: &[i32]) -> laravel::Result<()> {
    db::transaction(async |_| {
        if !sent.is_empty() {
            WebhookEvent::query()
                .filter(WebhookEvent::id.is_in(sent))
                .update()
                .sent(true)
                .await?;
        }
        WebhookOutbox::query()
            .filter(WebhookOutbox::id.is_in(ids) & WebhookOutbox::status.eq(OutboxStatus::InProgress))
            .update()
            .status(OutboxStatus::Processed)
            .await?;
        Ok(())
    })
    .await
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

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::Application;
    use serde_json::json;

    #[laravel::test(app = crate::testing::create)]
    async fn claimed_records_are_kept_and_not_claimed_again(_app: Application) -> laravel::Result<()> {
        let payload = json!({"id": 42});
        db::table("events")
            .insert(values! { id:42,payload:payload.clone() })
            .await?;
        db::table("events")
            .insert(values! { id:43,payload:json!({"id":43}),confirmed:true })
            .await?;
        db::table("webhook_outbox")
            .insert([values! { id:42 }, values! { id:43 }])
            .await?;

        let batch = claim().await?;
        assert_eq!(batch.ids, vec![42, 43]);
        assert_eq!(batch.events, vec![(42, payload.clone())]);
        assert_eq!(WebhookOutbox::find_or_fail(42).await?.status, OutboxStatus::InProgress);
        assert!(claim().await?.ids.is_empty());

        finish(&batch.ids, &[42]).await?;
        for id in batch.ids {
            assert_eq!(WebhookOutbox::find_or_fail(id).await?.status, OutboxStatus::Processed);
        }
        assert!(WebhookEvent::find_or_fail(42).await?.sent);
        assert!(!WebhookEvent::find_or_fail(43).await?.sent);
        assert_eq!(unconfirmed(0).await?, vec![payload]);
        assert!(claim().await?.ids.is_empty());
        Ok(())
    }
}
