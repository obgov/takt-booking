use crate::{events::BookingCreated, webhooks::worker};
use laravel::{
    event::{Event, listener},
    task,
};

/// Laravel вызывает listener после commit. Сетевой запрос выполняется в фоне.
#[listener]
pub async fn deliver_booking(event: Event<BookingCreated>) -> laravel::Result<()> {
    tracing::debug!(booking_id = event.id, "Booking committed");
    task::background(worker::run())
}
