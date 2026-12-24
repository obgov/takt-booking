use laravel::testing::prelude::*;

#[laravel::test]
async fn external_api_requires_credentials(app: Application) {
    app.get("/api/webhooks/unconfirmed").await.assert_status(401);
    app.post("/api/webhooks/confirm").await.assert_status(401);
    app.post("/api/demo").await.assert_status(404);
}

#[laravel::test]
async fn invalid_input_does_not_reach_the_database(app: Application) {
    app.get("/api/webhooks/unconfirmed?after=-1")
        .header("authorization", "Bearer test-token")
        .await
        .assert_status(400);
    app.post("/api/webhooks/confirm")
        .header("authorization", "Bearer test-token")
        .json(json!({"ids":[0]}))
        .await
        .assert_status(400);
}
