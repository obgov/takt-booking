use laravel::event::Event;

/// Уведомляет локальный обработчик о новой записи в очереди вебхуков.
#[derive(Event)]
pub struct BookingCreated {
    pub id: i32,
}
