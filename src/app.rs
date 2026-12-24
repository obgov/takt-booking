use crate::{config::services::Webhooks, http::middleware::HandleInertiaRequests, routes, webhooks::worker::Worker};
use laravel::{Application, foundation::ApplicationBuilder, inertia, time::ToSpan};

// Миграции и снимок схемы встраиваются в бинарник.
laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            // Listener и периодический тик используют общий worker и общий лимит доставки.
            app.singleton(async |app| {
                let config = app.config();
                let hooks = config.section::<Webhooks>();
                Ok(Worker::new(hooks.endpoint(config.app.env.is_local())))
            });
        })
        .with_ticks(|ticks, _| {
            // Сервер подбирает очередь при запуске и после пропущенных уведомлений.
            ticks
                .every(30.seconds(), crate::webhooks::worker::run)
                .name("webhook-outbox")
                .when(|host| host.is_server())
                .immediately();
        })
        .with_routing(|routing, config| {
            let demo = config.app.env.is_local() && config.section::<Webhooks>().demo();
            routing
                .web(routes::web::routes)
                .api(move |router| routes::api::routes(router, demo))
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // Протокол Inertia нужен страницам, а обработчики API возвращают JSON.
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
