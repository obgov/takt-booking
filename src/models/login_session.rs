use laravel::model::model;
use laravel::{auth::Authenticatable, hash::PasswordHash, str::Uuid, time::Timestamp};

/// Хранит роль отдельного входа. Профиль того же телефона может иметь другую сессию.
#[model(table = "login_sessions")]
pub struct LoginSession {
    pub id: i32,
    /// Секрет сессии, исключённый из сериализации модели.
    #[default]
    #[serde(skip)]
    pub token: Uuid,
    pub phone: String,
    pub account_role: String,
    pub expires: Timestamp,
}

impl Authenticatable for LoginSession {
    type Id = i32;
    const LOGIN_FIELD: &'static str = "phone";
    fn auth_id(&self) -> i32 {
        self.id
    }
    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }
    fn remember_token(&self) -> Option<&str> {
        None
    }
}
