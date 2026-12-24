use laravel::model::model;

/// Запись клиента на конкретный час. Уникальность задают slug, телефон и начало слота.
#[model]
pub struct Booking {
    pub id: i32,
    pub calendar: String,
    pub phone: String,
    /// Начало слота в миллисекундах UTC.
    pub starts_at: i64,
}
