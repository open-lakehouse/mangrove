//! The error type returned by the handler traits.
//!
//! Variants wrapping backend error sources (`object_store`, `olai-store`,
//! `olai-http`) only exist with the matching feature (`object-store`, `store`,
//! `cloud`), so a service that needs none of them doesn't pull those crates.

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Common Error: {source}")]
    Common {
        #[from]
        source: unitycatalog_common::Error,
    },

    #[cfg(feature = "object-store")]
    #[error("Object Store Error: {source}")]
    ObjectStore {
        #[from]
        source: object_store::Error,
    },

    #[error("Serialization Error: {source}")]
    SerDe {
        #[from]
        source: serde_json::Error,
    },

    #[error("Entity not found.")]
    NotFound,

    /// The parent catalog of a resource being created does not exist. Carries
    /// the catalog name. → 404 `CATALOG_DOES_NOT_EXIST`.
    #[error("Catalog '{0}' does not exist.")]
    CatalogDoesNotExist(String),

    /// The parent schema of a resource being created does not exist. Carries
    /// the schema's full name (`<catalog>.<schema>`). → 404
    /// `SCHEMA_DOES_NOT_EXIST`.
    #[error("Schema '{0}' does not exist.")]
    SchemaDoesNotExist(String),

    #[error("No or invalid token provided.")]
    Unauthenticated,

    #[error("Recipient is not allowed to read the entity.")]
    NotAllowed,

    #[error("Already exists")]
    AlreadyExists,

    #[error("Commit version conflict: {0}")]
    CommitVersionConflict(String),

    #[error("Update requirement conflict: {0}")]
    UpdateRequirementConflict(String),

    #[error("Resource exhausted: {0}")]
    ResourceExhausted(String),

    #[error("Invalid argument")]
    InvalidArgument(String),

    #[error("Invalid identifier: {0}")]
    InvalidIdentifier(#[from] uuid::Error),

    #[error("Missing recipient")]
    MissingRecipient,

    #[error("Generic error: {0}")]
    Generic(String),

    #[error("Not implemented: {0}")]
    NotImplemented(&'static str),

    #[cfg(feature = "cloud")]
    #[error("Cloud credential error: {source}")]
    CloudCredential {
        #[from]
        source: olai_http::Error,
    },

    #[cfg(feature = "store")]
    #[error("Resource store error: {source}")]
    ResourceStore {
        #[from]
        source: olai_store::Error,
    },
}

impl Error {
    pub fn generic(message: impl ToString) -> Self {
        Error::Generic(message.to_string())
    }

    pub fn invalid_argument(message: impl ToString) -> Self {
        Error::InvalidArgument(message.to_string())
    }

    /// The parent catalog `name` does not exist.
    pub fn catalog_does_not_exist(name: impl ToString) -> Self {
        Error::CatalogDoesNotExist(name.to_string())
    }

    /// The parent schema `full_name` (`<catalog>.<schema>`) does not exist.
    pub fn schema_does_not_exist(full_name: impl ToString) -> Self {
        Error::SchemaDoesNotExist(full_name.to_string())
    }

    /// Returns a machine-readable error code matching the UC API spec.
    pub fn error_code(&self) -> &str {
        match self {
            Error::NotFound => "RESOURCE_NOT_FOUND",
            Error::CatalogDoesNotExist(_) => "CATALOG_DOES_NOT_EXIST",
            Error::SchemaDoesNotExist(_) => "SCHEMA_DOES_NOT_EXIST",
            Error::AlreadyExists => "RESOURCE_ALREADY_EXISTS",
            Error::CommitVersionConflict(_) => "COMMIT_VERSION_CONFLICT",
            Error::UpdateRequirementConflict(_) => "UPDATE_REQUIREMENT_CONFLICT",
            Error::ResourceExhausted(_) => "RESOURCE_EXHAUSTED",
            Error::NotAllowed => "PERMISSION_DENIED",
            Error::Unauthenticated => "UNAUTHENTICATED",
            Error::InvalidArgument(_) => "INVALID_PARAMETER_VALUE",
            Error::InvalidIdentifier(_) => "INVALID_PARAMETER_VALUE",
            Error::MissingRecipient => "INVALID_PARAMETER_VALUE",
            Error::Common { source } => source.error_code(),
            #[cfg(feature = "object-store")]
            Error::ObjectStore { .. } => "INTERNAL_ERROR",
            Error::SerDe { .. } => "INTERNAL_ERROR",
            Error::Generic(_) => "INTERNAL_ERROR",
            Error::NotImplemented(_) => "NOT_IMPLEMENTED",
            #[cfg(feature = "cloud")]
            Error::CloudCredential { .. } => "INTERNAL_ERROR",
            #[cfg(feature = "store")]
            Error::ResourceStore { source } => match source {
                olai_store::Error::NotFound => "RESOURCE_NOT_FOUND",
                olai_store::Error::AlreadyExists => "RESOURCE_ALREADY_EXISTS",
                olai_store::Error::InvalidArgument(_) => "INVALID_PARAMETER_VALUE",
                olai_store::Error::InvalidIdentifier(_) => "INVALID_PARAMETER_VALUE",
                _ => "INTERNAL_ERROR",
            },
        }
    }
}

#[cfg(feature = "axum")]
mod response {
    use axum::extract::Json;
    use axum::http::StatusCode;
    use axum::response::{IntoResponse, Response};
    use tracing::{error, warn};
    use unitycatalog_common::ErrorResponse;

    use super::Error;

    const INTERNAL_ERROR: (StatusCode, &str) = (
        StatusCode::INTERNAL_SERVER_ERROR,
        "The request is not handled correctly due to a server error.",
    );

    const INVALID_ARGUMENT: (StatusCode, &str) = (
        StatusCode::BAD_REQUEST,
        "Invalid argument provided in the request.",
    );

    impl IntoResponse for Error {
        fn into_response(self) -> Response {
            let error_code = self.error_code().to_string();
            // An argument error's reason describes the request, so it is returned
            // to the client; every other error keeps a fixed message, so no
            // server-side detail leaks.
            let (status, message) = match &self {
                Error::Common { source } => {
                    let (status, message) = source.response_parts();
                    // A failed precondition names the missing server setup; it is
                    // meant for the client, unlike the other common messages.
                    let message = match source {
                        unitycatalog_common::Error::FailedPrecondition(detail) => detail,
                        _ => message,
                    };
                    (status, message)
                }
                // EXTERNAL ERRORS
                #[cfg(feature = "object-store")]
                Error::ObjectStore { source } => match source {
                    object_store::Error::NotFound { .. } => (
                        StatusCode::NOT_FOUND,
                        "The requested resource does not exist.",
                    ),
                    object_store::Error::AlreadyExists { .. } => {
                        (StatusCode::CONFLICT, "The resource already exists.")
                    }
                    _ => {
                        error!("Object store error: {}", source);
                        INTERNAL_ERROR
                    }
                },
                Error::SerDe { source } => {
                    error!("Serialization error: {}", source);
                    INTERNAL_ERROR
                }
                Error::NotFound => (
                    StatusCode::NOT_FOUND,
                    "The requested resource does not exist.",
                ),
                // The message names the missing parent, like the reference server.
                Error::CatalogDoesNotExist(_) | Error::SchemaDoesNotExist(_) => {
                    return (
                        StatusCode::NOT_FOUND,
                        Json(ErrorResponse {
                            error_code,
                            message: self.to_string(),
                        }),
                    )
                        .into_response();
                }
                Error::NotAllowed => (
                    StatusCode::FORBIDDEN,
                    "The request is forbidden from being fulfilled.",
                ),
                Error::AlreadyExists => (StatusCode::CONFLICT, "The resource already exists."),
                Error::CommitVersionConflict(message) => {
                    error!("Commit version conflict: {}", message);
                    (
                        StatusCode::CONFLICT,
                        "The commit version was already accepted by another writer.",
                    )
                }
                Error::UpdateRequirementConflict(message) => {
                    error!("Update requirement conflict: {}", message);
                    (
                        StatusCode::CONFLICT,
                        "An update requirement (assert-table-uuid / assert-etag) was not met.",
                    )
                }
                Error::ResourceExhausted(message) => {
                    error!("Resource exhausted: {}", message);
                    (
                        StatusCode::TOO_MANY_REQUESTS,
                        "The maximum number of unbackfilled commits for this table was reached.",
                    )
                }
                Error::Unauthenticated => (
                    StatusCode::UNAUTHORIZED,
                    "The request is unauthenticated. The bearer token is missing or incorrect.",
                ),
                Error::InvalidArgument(message) => {
                    warn!("Invalid argument: {}", message);
                    (StatusCode::BAD_REQUEST, message.as_str())
                }
                Error::InvalidIdentifier(e) => {
                    error!("Invalid identifier: {}", e);
                    INVALID_ARGUMENT
                }
                Error::Generic(message) => {
                    error!("Generic error: {}", message);
                    INTERNAL_ERROR
                }
                Error::NotImplemented(what) => {
                    error!("Not implemented: {}", what);
                    (StatusCode::NOT_IMPLEMENTED, "Endpoint not implemented yet.")
                }
                #[cfg(feature = "cloud")]
                Error::CloudCredential { source } => {
                    error!("Cloud credential error: {}", source);
                    INTERNAL_ERROR
                }
                Error::MissingRecipient => {
                    error!("Failed to extract recipient from request");
                    (
                        StatusCode::BAD_REQUEST,
                        "Failed to extract recipient from request",
                    )
                }
                #[cfg(feature = "store")]
                Error::ResourceStore { source } => match source {
                    olai_store::Error::NotFound => (
                        StatusCode::NOT_FOUND,
                        "The requested resource does not exist.",
                    ),
                    olai_store::Error::AlreadyExists => {
                        (StatusCode::CONFLICT, "The resource already exists.")
                    }
                    olai_store::Error::InvalidArgument(msg) => {
                        warn!("Invalid argument: {}", msg);
                        (StatusCode::BAD_REQUEST, msg.as_str())
                    }
                    _ => {
                        error!("Resource store error: {}", source);
                        INTERNAL_ERROR
                    }
                },
            };

            (
                status,
                Json(ErrorResponse {
                    error_code,
                    message: message.to_string(),
                }),
            )
                .into_response()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn parent_does_not_exist_codes() {
        let err = Error::catalog_does_not_exist("cat");
        assert_eq!(err.error_code(), "CATALOG_DOES_NOT_EXIST");
        assert_eq!(err.to_string(), "Catalog 'cat' does not exist.");
        let err = Error::schema_does_not_exist("cat.sch");
        assert_eq!(err.error_code(), "SCHEMA_DOES_NOT_EXIST");
        assert_eq!(err.to_string(), "Schema 'cat.sch' does not exist.");
    }

    #[cfg(feature = "axum")]
    #[test]
    fn parent_does_not_exist_is_404() {
        use axum::http::StatusCode;
        use axum::response::IntoResponse;

        for err in [
            Error::catalog_does_not_exist("cat"),
            Error::schema_does_not_exist("cat.sch"),
        ] {
            assert_eq!(err.into_response().status(), StatusCode::NOT_FOUND);
        }
    }

    /// The status and the `{ error_code, message }` body `err` replies with.
    #[cfg(feature = "axum")]
    async fn reply(err: Error) -> (axum::http::StatusCode, serde_json::Value) {
        use axum::response::IntoResponse;

        let response = err.into_response();
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, serde_json::from_slice(&body).unwrap())
    }

    #[cfg(feature = "axum")]
    #[tokio::test]
    async fn invalid_argument_returns_its_reason() {
        use axum::http::StatusCode;

        let common = unitycatalog_common::Error::invalid_argument("storage root must be a URL");
        for (err, reason) in [
            (
                Error::invalid_argument("unknown principal 'x'"),
                "unknown principal 'x'",
            ),
            (Error::from(common), "storage root must be a URL"),
        ] {
            let (status, body) = reply(err).await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert_eq!(
                body,
                serde_json::json!({ "errorCode": "INVALID_PARAMETER_VALUE", "message": reason })
            );
        }
    }

    #[cfg(feature = "axum")]
    #[tokio::test]
    async fn other_errors_keep_their_generic_message() {
        use axum::http::StatusCode;

        let internal = "The request is not handled correctly due to a server error.";
        let common = unitycatalog_common::Error::generic("pool at 10.0.0.1 exhausted");
        for (err, status, code, message) in [
            (
                Error::generic("connection to db.internal refused"),
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                internal,
            ),
            (
                Error::from(common),
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL_ERROR",
                internal,
            ),
            (
                Error::InvalidIdentifier(uuid::Uuid::parse_str("nope").unwrap_err()),
                StatusCode::BAD_REQUEST,
                "INVALID_PARAMETER_VALUE",
                "Invalid argument provided in the request.",
            ),
            (
                Error::CommitVersionConflict("version 7 held by writer-42".into()),
                StatusCode::CONFLICT,
                "COMMIT_VERSION_CONFLICT",
                "The commit version was already accepted by another writer.",
            ),
        ] {
            let (got, body) = reply(err).await;
            assert_eq!(got, status);
            assert_eq!(
                body,
                serde_json::json!({ "errorCode": code, "message": message })
            );
        }
    }
}
