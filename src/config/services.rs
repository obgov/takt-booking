use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Webhooks {
    #[env("WEBHOOK_URL")]
    pub url: Option<String>,
    /// Входящий Bearer-токен для получения и подтверждения событий.
    #[env("WEBHOOK_API_TOKEN")]
    pub token: Option<String>,
    #[env("SERVER_PORT", default = 8000)]
    port: u16,
}
impl Webhooks {
    pub fn demo(&self) -> bool {
        self.url.as_deref().is_none_or(str::is_empty)
    }

    /// Без внешнего URL локальный сервер отправляет события своему демо-приёмнику.
    pub fn endpoint(&self, local: bool) -> Option<String> {
        self.url
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| local.then(|| format!("http://127.0.0.1:{}/api/demo", self.port)))
    }
}
