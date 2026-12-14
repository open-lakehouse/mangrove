//! Table creation over the REST API, against the in-process server
//! ([`embed::start`]) on an in-memory SQLite store: a table needs an existing
//! parent schema, and a refused create leaves no orphan behind (#393).
#![cfg(feature = "sqlite")]

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;
use unitycatalog_server::config::Config;
use unitycatalog_server::embed;

const TABLES: &str = "/api/2.1/unity-catalog/tables";
const SCHEMAS: &str = "/api/2.1/unity-catalog/schemas";
const CATALOGS: &str = "/api/2.1/unity-catalog/catalogs";

/// A metric-view definition: a table with no storage of its own, so creating
/// it needs no credential or external location.
const METRIC_VIEW_YAML: &str = "version: \"1.1\"\nsource: cat.sch.orders\n\
                                measures:\n  - name: revenue\n    expr: SUM(price)\n";

/// A server whose metastore managed root is a local directory under `dir`, so
/// managed catalogs can be created without a storage root of their own.
async fn app(dir: &std::path::Path) -> Router {
    let data = std::fs::canonicalize(dir).unwrap().join("data");
    std::fs::create_dir(&data).unwrap();
    let yaml = format!(
        r#"
managed_storage_root: file://{data}
local_storage:
  allowed-roots: ["{data}"]
"#,
        data = data.display(),
    );
    let mut config: Config = serde_yml::from_str(&yaml).unwrap();
    config.ui.serve = false;
    embed::start(&config).await.unwrap().router
}

async fn call(app: &Router, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, body)
}

fn metric_view(catalog: &str, schema: &str, name: &str) -> Value {
    json!({
        "name": name,
        "catalog_name": catalog,
        "schema_name": schema,
        "table_type": "METRIC_VIEW",
        "view_definition": METRIC_VIEW_YAML,
    })
}

#[tokio::test]
async fn create_table_in_missing_schema_is_schema_does_not_exist_and_stores_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let app = app(dir.path()).await;

    // The catalog exists; only the schema is missing.
    let (status, body) = call(&app, "POST", CATALOGS, Some(json!({ "name": "cat" }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = call(
        &app,
        "POST",
        TABLES,
        Some(metric_view("cat", "missing", "orphan")),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["errorCode"], "SCHEMA_DOES_NOT_EXIST", "{body}");
    assert_eq!(
        body["message"], "Schema 'cat.missing' does not exist.",
        "{body}"
    );

    // The schema is checked before the storage location, so an external table
    // whose location no external location covers is refused the same way.
    let (status, body) = call(
        &app,
        "POST",
        TABLES,
        Some(json!({
            "name": "ext",
            "catalog_name": "cat",
            "schema_name": "missing",
            "table_type": "EXTERNAL",
            "data_source_format": "DELTA",
            "storage_location": "s3://bucket/uncovered/ext",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["errorCode"], "SCHEMA_DOES_NOT_EXIST", "{body}");

    // No orphan table was persisted under the missing schema.
    let (status, body) = call(&app, "GET", &format!("{TABLES}/cat.missing.orphan"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let (status, body) = call(&app, "GET", &format!("{TABLES}/cat.missing.ext"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let (status, body) = call(
        &app,
        "GET",
        &format!("{TABLES}?catalog_name=cat&schema_name=missing"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let listed = body["tables"].as_array().map_or(0, Vec::len);
    assert_eq!(listed, 0, "{body}");

    // Creating the schema afterwards does not surface a stale table either.
    let (status, body) = call(
        &app,
        "POST",
        SCHEMAS,
        Some(json!({ "name": "missing", "catalog_name": "cat" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = call(&app, "GET", &format!("{TABLES}/cat.missing.orphan"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}

#[tokio::test]
async fn create_table_in_existing_schema_succeeds() {
    let dir = tempfile::tempdir().unwrap();
    let app = app(dir.path()).await;

    let (status, body) = call(&app, "POST", CATALOGS, Some(json!({ "name": "cat" }))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body) = call(
        &app,
        "POST",
        SCHEMAS,
        Some(json!({ "name": "sch", "catalog_name": "cat" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = call(&app, "POST", TABLES, Some(metric_view("cat", "sch", "mv"))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["full_name"], "cat.sch.mv", "{body}");

    let (status, body) = call(&app, "GET", &format!("{TABLES}/cat.sch.mv"), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["schema_name"], "sch", "{body}");
}
