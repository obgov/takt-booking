use crate::models::WebhookEvent;
use laravel::console::{Console, command};

/// Показывает число событий, которые ещё ждут подтверждения получателя.
#[command("webhooks:status")]
async fn status(console: &mut Console) -> laravel::Result<()> {
    let count = WebhookEvent::query()
        .filter(WebhookEvent::confirmed.eq(false))
        .count()
        .await?;
    console.line(format!("Unconfirmed webhooks: {count}"));
    Ok(())
}
