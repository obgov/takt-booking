use laravel::testing::prelude::*;

#[laravel::test]
async fn calendar_pages_render(app: Application) {
    for path in ["/", "/admin", "/client", "/c/forma"] {
        app.get(path).await.assert_ok().assert_inertia().component("Calendar");
    }
}
