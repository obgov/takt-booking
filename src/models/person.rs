use laravel::model::model;

/// Профиль по нормализованному телефону. Роль хранится в сессии.
#[model(table = "people")]
pub struct Person {
    pub id: i32,
    pub phone: String,
    pub fullname: String,
}
