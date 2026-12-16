//! The finalize request carries `full_name` and `version` in the body as well as
//! the path: UC OSS (v0.7.0) rejects a finalize without them (#378).
#![cfg(all(feature = "model_versions", not(target_arch = "wasm32")))]

use mockito::{Matcher, Server};
use olai_http::CloudClient;
use serde_json::json;
use unitycatalog_client::codegen::model_versions::ModelVersionServiceClient;
use unitycatalog_common::models::model_versions::v1::FinalizeModelVersionRequest;
use url::Url;

#[tokio::test]
async fn test_finalize_model_version_sends_path_fields_in_body() {
    let mut server = Server::new_async().await;
    let finalize = server
        .mock("PATCH", "/models/main.default.model/versions/3/finalize")
        .match_body(Matcher::PartialJson(json!({
            "full_name": "main.default.model",
            "version": "3",
        })))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(r#"{"model_name":"model","version":"3","status":"READY"}"#)
        .create_async()
        .await;

    let client = ModelVersionServiceClient::new(
        CloudClient::new_unauthenticated(),
        Url::parse(&server.url()).unwrap(),
    );
    let request = FinalizeModelVersionRequest {
        full_name: "main.default.model".to_string(),
        version: 3,
        ..Default::default()
    };
    let version = client.finalize_model_version(&request).await.unwrap();
    assert_eq!(version.version, 3);

    finalize.assert_async().await;
}
