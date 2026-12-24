use laravel::model::model;
use serde_json::Value;

/// История вебхуков сохраняется после снятия ID с очереди и отмены записи.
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
}
