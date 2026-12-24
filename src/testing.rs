use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Создаёт приложение для тестов на основе `.env.testing` или `.env` с переопределениями ниже.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .with_env("WEBHOOK_URL", "https://example.test/events")
        .with_env("WEBHOOK_API_TOKEN", "test-token")
        // Laravel разворачивает тестовую схему из миграций и откатывает изменения тестов.
        .refresh_database()
}
