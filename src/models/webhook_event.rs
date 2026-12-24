use laravel::{Enum, model::model};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// История вебхуков сохраняется после обработки очереди и отмены брони.
#[model(table = "events")]
pub struct WebhookEvent {
    pub id: i32,
    pub payload: Value,
    /// Исходящий POST завершился успешным HTTP-статусом.
    #[default]
    pub sent: bool,
    /// Получатель подтвердил обработку события.
    #[default]
    pub confirmed: bool,
}

#[model(table = "webhook_outbox")]
pub struct WebhookOutbox {
    pub id: i32,
    #[default]
    pub status: OutboxStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OutboxStatus {
    Pending,
    InProgress,
    Processed,
}
