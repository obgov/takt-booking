use laravel::{
    http::client::{Client, reqwest},
    task,
    time::ToSpan,
};
use serde_json::Value;

pub struct Sender {
    http: Client,
    url: String,
}

impl Sender {
    pub fn new(url: String) -> Self {
        // Клиент переиспользует соединения. Повторы и редиректы нарушили бы лимит в один POST.
        let http = Client::new().timeout(3.seconds()).configure_transport(|transport| {
            transport
                .retry(reqwest::retry::never())
                .redirect(reqwest::redirect::Policy::none())
        });
        Self { http, url }
    }

    /// Возвращает ID событий, для которых приёмник ответил HTTP 2xx.
    pub async fn send(&self, events: Vec<(i32, Value)>) -> laravel::Result<Vec<i32>> {
        // Ошибку отдельного POST превращаем в None, иначе task::map отменит всю пачку.
        let results = task::map(events, 10, async |(id, body)| {
            // URL приёмника может содержать секретные параметры.
            let response = self.http.post(&self.url).redact_url().json(body).await;
            match response {
                Ok(r) if r.successful() => return Ok::<_, laravel::Error>(Some(id)),
                Ok(r) => tracing::warn!(event_id = id, status = %r.status(), "Webhook rejected"),
                Err(e) => tracing::warn!(event_id = id, error = %e, "Webhook request failed"),
            }
            Ok(None)
        })
        .await?;
        Ok(results.into_iter().flatten().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::{Application, http::client};
    use serde_json::json;

    fn application() -> Application {
        Application::configure()
            .replace_env(laravel::config::Env::default())
            .create()
    }

    #[laravel::test(app = application)]
    async fn failures_do_not_cancel_the_batch_or_trigger_retries(_app: Application) {
        let http = client::fake().with(
            "example.test/*",
            client::sequence()
                .push(500)
                .push(204)
                .push(client::failed_connection())
                .push(302)
                .push(200),
        );
        let sender = Sender::new("https://example.test/events".into());
        let events = (1..=5).map(|id| (id, json!({"id":id}))).collect();
        let sent = sender.send(events).await.unwrap();
        assert_eq!(sent, vec![2, 5]);
        http.assert_sent_count(5);
    }
}
