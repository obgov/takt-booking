use app::models::{LoginSession, Person};
use laravel::{model::create, testing::prelude::*};

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn malformed_booking_input_returns_json(app: Application) {
    app.post("/api/booking")
        .json(json!({"op":"cancel","id":"invalid"}))
        .await
        .assert_status(400)
        .assert_json(json!({"error":"Проверьте данные запроса"}));
}

#[laravel::test]
async fn demo_login_is_disabled_outside_local(app: Application) {
    app.post("/api/booking")
        .json(json!({"op":"login","phone":"79000000001","name":"Тест Клиент","code":"0000"}))
        .await
        .assert_status(403)
        .assert_cookie_missing("takt");
}

#[laravel::test]
async fn demo_session_cannot_access_the_admin_account_outside_local(app: Application) -> laravel::Result<()> {
    let person = create!(Person {
        phone: "79000000001",
        fullname: "Тест Администратор"
    })
    .await?;
    let session = create!(LoginSession {
        phone: &person.phone,
        account_role: "admin",
        expires: laravel::now().plus(1.day()).timestamp()
    })
    .await?;

    app.post("/api/booking")
        .cookie("takt", session.token.to_string())
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({"role":null,"name":null}));
    Ok(())
}

fn app_without_webhook_url() -> Application {
    app::testing::configure().with_env("WEBHOOK_URL", "").create()
}

#[laravel::test(app = app_without_webhook_url)]
async fn missing_webhook_url_does_not_enable_demo_receiver_outside_local(app: Application) {
    app.post("/api/demo").json(json!({})).await.assert_status(404);
}
