use super::{repository, sender::Sender};

use std::sync::atomic::{AtomicUsize, Ordering};

/// Объединяет уведомления в одном цикле доставки и ограничивает число параллельных POST.
pub struct Worker {
    sender: Option<Sender>,
    signals: AtomicUsize,
}

impl Worker {
    pub fn new(url: Option<String>) -> Self {
        Self {
            sender: url.map(Sender::new),
            signals: AtomicUsize::new(0),
        }
    }

    async fn drain(&self, sender: &Sender) -> laravel::Result<()> {
        loop {
            let batch = repository::claim().await?;
            if batch.ids.is_empty() {
                return Ok(());
            }
            let more = batch.may_have_more();
            let count = batch.events.len();
            let sent = sender.send(batch.events).await?;
            repository::finish(&batch.ids, &sent).await?;
            tracing::info!(sent = sent.len(), count, "Webhook batch processed");
            if !more {
                return Ok(());
            }
        }
    }
}

pub async fn run() -> laravel::Result<()> {
    let worker = laravel::resolve::<Worker>().await?;
    // Без отправителя очередь остаётся доступной для будущей настройки доставки.
    let Some(sender) = &worker.sender else {
        return Ok(());
    };
    // Только переход счётчика с нуля на единицу запускает обработку.
    if worker.signals.fetch_add(1, Ordering::AcqRel) != 0 {
        return Ok(());
    }
    let mut pending = 1;
    loop {
        if let Err(error) = worker.drain(sender).await {
            // Разрешаем следующему событию бронирования снова запустить обработку очереди.
            worker.signals.store(0, Ordering::Release);
            return Err(error);
        }
        // Сигналы, поступившие во время HTTP, требуют ещё одного прохода.
        pending = worker.signals.fetch_sub(pending, Ordering::AcqRel) - pending;
        if pending == 0 {
            return Ok(());
        }
    }
}
