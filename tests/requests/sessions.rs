use axum::http::StatusCode;
use fittracker::{app::App, models::users};
use loco_rs::testing::prelude::*;
use serde_json::json;

#[tokio::test]
async fn new_account_can_sign_in_with_native_password_hash() {
    request_with_create_db::<App, _, _>(|server, ctx| async move {
        let user = users::Model::create(&ctx.db, " Test@Example.com ", "a-test-password")
            .await
            .unwrap();
        assert_eq!(user.email, "test@example.com");
        assert!(user.password_digest.starts_with("$argon2"));

        let response = server
            .post("/api/session")
            .add_header("origin", "http://localhost:5150")
            .json(&json!({ "email": user.email, "password": "a-test-password" }))
            .await;
        response.assert_status(StatusCode::OK);
        let header = response
            .headers()
            .get("set-cookie")
            .unwrap()
            .to_str()
            .unwrap();
        assert!(header.contains("HttpOnly"));
    })
    .await;
}
