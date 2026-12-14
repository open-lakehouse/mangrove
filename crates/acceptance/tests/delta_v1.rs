//! The Delta v1 API over HTTP against the real server stack, in-process.
//!
//! Every test starts its own [`TestServer`]: the service `uc-server serve`
//! builds, over in-memory SQLite and a temporary `file://` managed root. Unlike
//! `crates/delta-api/tests` (the contract against an in-memory fake backend),
//! this covers the server's `DeltaBackend` adapter: catalog lookups, staging
//! reservations in the resource store, the commit coordinator and `file://`
//! credential vending.
//!
//! The wire assertions follow the docs-factory Delta API semantics script
//! (protocol negotiation, error shapes, staging, etag conflicts).

use futures::StreamExt;
use reqwest::StatusCode;
use rstest::rstest;
use serde_json::{Value, json};
use unitycatalog_acceptance::JourneyContext;
use unitycatalog_acceptance::checks::managed_delta::create_commit_read;
use unitycatalog_acceptance::conformance::{Target, extended_checks, run};
use unitycatalog_acceptance::server::TestServer;
use unitycatalog_common::credentials::v1::{AwsIamRoleConfig, Purpose};

const CATALOG: &str = "unity";
const SCHEMA: &str = "default";

/// A started server with catalog `unity` and schema `default`.
async fn server() -> (TestServer, JourneyContext) {
    let server = TestServer::start().await.expect("start server");
    let ctx = server.context().expect("context");
    ctx.create_catalog(CATALOG).await.expect("create catalog");
    ctx.client()
        .create_schema(SCHEMA, CATALOG)
        .await
        .expect("create schema");
    (server, ctx)
}

fn delta_url(server: &TestServer, path: &str) -> String {
    format!("{}/api/2.1/unity-catalog/delta/v1{path}", server.url())
}

fn table_path(table: &str) -> String {
    format!("/catalogs/{CATALOG}/schemas/{SCHEMA}/tables/{table}")
}

async fn get(server: &TestServer, path: &str) -> (StatusCode, Value) {
    let response = reqwest::get(delta_url(server, path)).await.unwrap();
    let status = response.status();
    (status, response.json().await.unwrap_or(Value::Null))
}

async fn post(server: &TestServer, path: &str, body: &Value) -> (StatusCode, Value) {
    let response = reqwest::Client::new()
        .post(delta_url(server, path))
        .json(body)
        .send()
        .await
        .unwrap();
    let status = response.status();
    (status, response.json().await.unwrap_or(Value::Null))
}

/// The Delta error `type` of an error response body.
fn error_type(body: &Value) -> &str {
    body["error"]["type"].as_str().unwrap_or_default()
}

/// Create a managed table through the staging flow, with one data commit.
async fn managed_table(ctx: &JourneyContext, table: &str) {
    let rows = create_commit_read(ctx.client(), CATALOG, SCHEMA, table)
        .await
        .expect("managed create + commit + read");
    assert_eq!(rows, 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn get_config_negotiates_the_protocol() {
    let (server, _ctx) = server().await;
    let (status, body) = get(
        &server,
        &format!("/config?catalog={CATALOG}&protocol-versions=1.0"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["protocol-version"], "1.0");
    let endpoints: Vec<&str> = body["endpoints"]
        .as_array()
        .expect("endpoints")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for endpoint in [
        "POST /v1/catalogs/{catalog}/schemas/{schema}/staging-tables",
        "POST /v1/catalogs/{catalog}/schemas/{schema}/tables",
        "GET /v1/catalogs/{catalog}/schemas/{schema}/tables/{table}",
        "POST /v1/catalogs/{catalog}/schemas/{schema}/tables/{table}",
    ] {
        assert!(
            endpoints.contains(&endpoint),
            "{endpoint} not in {endpoints:?}"
        );
    }
}

#[rstest]
#[case::missing_catalog("/config?protocol-versions=1.0", StatusCode::BAD_REQUEST, None)]
#[case::missing_protocol_versions("/config?catalog=unity", StatusCode::BAD_REQUEST, None)]
#[case::unsupported_version(
    "/config?catalog=unity&protocol-versions=9.9",
    StatusCode::BAD_REQUEST,
    None
)]
#[case::unknown_catalog(
    "/config?catalog=nope&protocol-versions=1.0",
    StatusCode::NOT_FOUND,
    Some("NoSuchCatalogException")
)]
#[tokio::test(flavor = "multi_thread")]
async fn get_config_rejects(
    #[case] path: &str,
    #[case] status: StatusCode,
    #[case] kind: Option<&str>,
) {
    let (server, _ctx) = server().await;
    let (actual, body) = get(&server, path).await;
    assert_eq!(actual, status, "{body}");
    if let Some(kind) = kind {
        assert_eq!(error_type(&body), kind, "{body}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn staging_reserves_a_managed_location_under_the_root() {
    let (server, _ctx) = server().await;
    let (status, body) = post(
        &server,
        &format!("/catalogs/{CATALOG}/schemas/{SCHEMA}/staging-tables"),
        &json!({ "name": "staged" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let table_id = body["table-id"].as_str().expect("table-id");
    let location = body["location"].as_str().expect("location");
    assert!(
        location.starts_with(&server.storage_root()),
        "{location} is not under {}",
        server.storage_root()
    );
    assert!(
        location.ends_with(table_id),
        "{location} does not end in {table_id}"
    );
    assert!(!location.ends_with('/'), "{location}");
    assert!(
        body["required-protocol"]["min-reader-version"].is_number(),
        "{body}"
    );
    assert!(body["required-properties"].is_object(), "{body}");

    // Staging alone doesn't create a table.
    let (status, _) = get(&server, &table_path("staged")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn managed_create_requires_the_catalog_managed_contract() {
    let (server, _ctx) = server().await;
    let (_, staging) = post(
        &server,
        &format!("/catalogs/{CATALOG}/schemas/{SCHEMA}/staging-tables"),
        &json!({ "name": "bare" }),
    )
    .await;

    // A create without the required protocol features and properties.
    let (status, body) = post(
        &server,
        &format!("/catalogs/{CATALOG}/schemas/{SCHEMA}/tables"),
        &json!({
            "name": "bare",
            "location": staging["location"],
            "table-type": "MANAGED",
            "columns": { "type": "struct", "fields": [
                { "name": "id", "type": "long", "nullable": true, "metadata": {} }
            ] },
            "protocol": { "min-reader-version": 1, "min-writer-version": 2 },
            "properties": { "io.unitycatalog.tableId": staging["table-id"] },
            "last-commit-timestamp-ms": 0,
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, _) = get(&server, &table_path("bare")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test(flavor = "multi_thread")]
async fn managed_lifecycle_serves_the_ratified_commits() {
    let (server, ctx) = server().await;
    managed_table(&ctx, "events").await;

    let (status, body) = get(&server, &table_path("events")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["metadata"]["table-type"], "MANAGED");
    assert_eq!(body["latest-table-version"], 1, "{body}");
    let commits = body["commits"].as_array().expect("commits");
    assert_eq!(commits.len(), 1, "{body}");
    assert_eq!(commits[0]["version"], 1);

    // The seeder echoes the location back with a trailing slash; the table keeps
    // the reservation's spelling, which engines join `/_delta_log` onto.
    let location = body["metadata"]["location"].as_str().expect("location");
    assert!(!location.ends_with('/'), "{location}");
    assert!(location.starts_with(&server.storage_root()), "{location}");

    // tableExists answers 204, not 200 (see openapi/delta.yaml).
    let status = reqwest::Client::new()
        .head(delta_url(&server, &table_path("events")))
        .send()
        .await
        .unwrap()
        .status();
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test(flavor = "multi_thread")]
async fn update_with_a_stale_etag_conflicts() {
    let (server, ctx) = server().await;
    managed_table(&ctx, "events").await;
    let (_, loaded) = get(&server, &table_path("events")).await;
    let uuid = loaded["metadata"]["table-uuid"].clone();
    let etag = loaded["metadata"]["etag"].clone();
    assert!(etag.is_string(), "{loaded}");

    let set_comment = |etag: Value, comment: &str| {
        json!({
            "requirements": [
                { "type": "assert-table-uuid", "uuid": uuid },
                { "type": "assert-etag", "etag": etag },
            ],
            "updates": [ { "action": "set-table-comment", "comment": comment } ],
        })
    };

    // The current etag wins and moves the etag on ...
    let (status, body) = post(
        &server,
        &table_path("events"),
        &set_comment(etag.clone(), "one"),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_ne!(body["metadata"]["etag"], etag, "{body}");

    // ... so a writer still holding the old one conflicts.
    let (status, body) = post(&server, &table_path("events"), &set_comment(etag, "two")).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(
        error_type(&body),
        "UpdateRequirementConflictException",
        "{body}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn local_tables_vend_no_secrets() {
    let (server, ctx) = server().await;
    managed_table(&ctx, "events").await;
    for operation in ["READ", "READ_WRITE"] {
        let (status, body) = get(
            &server,
            &format!("{}/credentials?operation={operation}", table_path("events")),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{operation}: {body}");
        let creds = body["storage-credentials"]
            .as_array()
            .expect("storage-credentials");
        for cred in creds {
            assert!(
                cred["config"].as_object().is_none_or(|c| c.is_empty()),
                "{operation}: file:// vended secrets: {body}"
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn unknown_tables_are_not_found() {
    let (server, _ctx) = server().await;
    let (status, body) = get(&server, &table_path("missing")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(error_type(&body), "NoSuchTableException", "{body}");
}

/// An EXTERNAL create of `orphan` under a registered external location, so the
/// create gets past the containment check and reaches the schema lookup.
async fn external_create_body(server: &TestServer, ctx: &JourneyContext) -> Value {
    let ext_root = format!("{}external", server.storage_root());
    ctx.client()
        .create_credential("ext_cred", Purpose::Storage)
        .with_aws_iam_role(AwsIamRoleConfig {
            role_arn: "arn:aws:iam::123456789012:role/test".to_string(),
            ..Default::default()
        })
        .await
        .expect("create credential");
    ctx.client()
        .create_external_location("ext_loc", &ext_root, "ext_cred")
        .await
        .expect("create external location");
    json!({
        "name": "orphan",
        "location": format!("{ext_root}/orphan"),
        "table-type": "EXTERNAL",
        "columns": { "type": "struct", "fields": [
            { "name": "id", "type": "long", "nullable": true, "metadata": {} }
        ] },
        "protocol": { "min-reader-version": 1, "min-writer-version": 2 },
        "properties": {},
        "last-commit-timestamp-ms": 0,
    })
}

/// A MANAGED create of `orphan` in `schema` that honors the catalog-managed
/// contract, adopting a reservation staged while `schema` existed. `schema` is
/// dropped afterwards (staging itself refuses a missing schema), so the create
/// gets past the reservation checks and reaches the schema lookup.
async fn managed_create_body(server: &TestServer, ctx: &JourneyContext, schema: &str) -> Value {
    ctx.client()
        .create_schema(schema, CATALOG)
        .await
        .expect("create schema");
    let (status, staging) = post(
        server,
        &format!("/catalogs/{CATALOG}/schemas/{schema}/staging-tables"),
        &json!({ "name": "orphan" }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{staging}");
    ctx.client()
        .schema(CATALOG, schema)
        .delete()
        .await
        .expect("delete schema");

    // Honor exactly what the staging response requires; a `null` required value
    // means "any valid value".
    let mut properties: serde_json::Map<String, Value> = staging["required-properties"]
        .as_object()
        .expect("required-properties")
        .iter()
        .map(|(k, v)| {
            let v = v.as_str().unwrap_or("true");
            (k.clone(), Value::from(v))
        })
        .collect();
    properties.insert(
        "io.unitycatalog.tableId".to_string(),
        staging["table-id"].clone(),
    );
    json!({
        "name": "orphan",
        "location": staging["location"],
        "table-type": "MANAGED",
        "columns": { "type": "struct", "fields": [
            { "name": "id", "type": "long", "nullable": true, "metadata": {} }
        ] },
        "protocol": staging["required-protocol"],
        "properties": properties,
        "last-commit-timestamp-ms": 0,
    })
}

#[rstest]
#[case::external("EXTERNAL")]
#[case::managed("MANAGED")]
#[tokio::test(flavor = "multi_thread")]
async fn create_in_a_missing_schema_is_refused(#[case] table_type: &str) {
    let (server, ctx) = server().await;
    let ghost = "ghost";
    let tables_path = format!("/catalogs/{CATALOG}/schemas/{ghost}/tables");
    let create = match table_type {
        "EXTERNAL" => external_create_body(&server, &ctx).await,
        "MANAGED" => managed_create_body(&server, &ctx, ghost).await,
        other => unreachable!("table type {other}"),
    };

    let (status, body) = post(&server, &tables_path, &create).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(error_type(&body), "NoSuchSchemaException", "{body}");

    // Nothing was stored: the table doesn't load ...
    let (status, body) = get(&server, &format!("{tables_path}/orphan")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(error_type(&body), "NoSuchTableException", "{body}");

    // ... and once the schema exists it lists no table, and the same create
    // (same location, and for MANAGED the same still-unconsumed reservation)
    // succeeds.
    ctx.client()
        .create_schema(ghost, CATALOG)
        .await
        .expect("create schema");
    let tables = ctx
        .client()
        .list_tables(CATALOG, ghost)
        .into_stream()
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
        .expect("list tables");
    assert!(tables.is_empty(), "orphan table stored: {tables:?}");
    let (status, body) = post(&server, &tables_path, &create).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

/// The parent schema is checked before the external location, as REST
/// `create_table` does: an EXTERNAL create in a missing schema at a location no
/// external location covers answers the schema error, not the location error.
#[tokio::test(flavor = "multi_thread")]
async fn external_create_in_a_missing_schema_outside_any_external_location() {
    let (server, _ctx) = server().await;
    // No external location is registered, so nothing covers this location.
    let create = json!({
        "name": "orphan",
        "location": format!("{}uncovered/orphan", server.storage_root()),
        "table-type": "EXTERNAL",
        "columns": { "type": "struct", "fields": [
            { "name": "id", "type": "long", "nullable": true, "metadata": {} }
        ] },
        "protocol": { "min-reader-version": 1, "min-writer-version": 2 },
        "properties": {},
        "last-commit-timestamp-ms": 0,
    });

    let ghost_tables = format!("/catalogs/{CATALOG}/schemas/ghost/tables");
    let (status, body) = post(&server, &ghost_tables, &create).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(error_type(&body), "NoSuchSchemaException", "{body}");

    // The location really is uncovered: in an existing schema the same create
    // answers the location error, and stores nothing.
    let tables_path = format!("/catalogs/{CATALOG}/schemas/{SCHEMA}/tables");
    let (status, body) = post(&server, &tables_path, &create).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = get(&server, &format!("{tables_path}/orphan")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
}

/// The conformance battery `integration_oss_rust` runs in CI, here in-process,
/// so it also runs locally without booting a server.
#[tokio::test(flavor = "multi_thread")]
async fn conformance_in_process() {
    let server = TestServer::start().await.expect("start server");
    let ctx = server.context().expect("context");
    let report = run(Target::OssRust, &ctx, extended_checks()).await;
    assert!(
        report.no_unexpected_failures(),
        "unexpected conformance failures: {:?}",
        report
            .unexpected_failures()
            .iter()
            .map(|c| c.name)
            .collect::<Vec<_>>()
    );
}
