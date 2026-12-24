use laravel::model::model;
use serde_json::Value;

#[model]
pub struct Calendar {
    pub id: i32,
    /// Постоянный идентификатор публичной ссылки, который назначает PostgreSQL.
    #[default]
    pub slug: String,
    pub owner: String,
    pub title: String,
    /// Правила недели по московскому времени. Формат проверяет Schedule::parse.
    pub schedule: Value,
}
