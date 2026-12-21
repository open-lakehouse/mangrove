/// A convenience type for declaring Results in the Delta Sharing libraries.
pub type Result<T, E = Error> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Entity not found.")]
    NotFound,

    #[error("Already exists")]
    AlreadyExists,

    #[error("Invalid table location: {0}")]
    InvalidTableLocation(String),

    #[error("Invalid Argument: {0}")]
    InvalidArgument(String),

    #[error("Unauthenticated: {0}")]
    Unauthenticated(String),

    #[error("Invalid identifier: {0}")]
    InvalidIdentifier(#[from] uuid::Error),

    #[error("Generic error: {0}")]
    Generic(String),

    #[error(transparent)]
    SerDe(#[from] serde_json::Error),

    #[error("invalid url: {0}")]
    InvalidUrl(#[from] url::ParseError),

    #[error("Conflict")]
    Conflict,

    /// The request is valid but the server is not set up to serve it, e.g. a
    /// credential kind whose vending is disabled or not compiled in. The message
    /// names the missing setup and is shown to the client.
    #[error("Failed precondition: {0}")]
    FailedPrecondition(String),

    // The resource-store error is native-only (feature `store`); on wasm the store
    // backend is absent so this variant does not exist.
    #[cfg(feature = "store")]
    #[error(transparent)]
    ResourceStore(olai_store::Error),
}

/// Flatten the store's common error variants onto the native ones so callers can
/// match `Error::NotFound` / `Error::AlreadyExists` / `Error::Conflict` uniformly
/// regardless of which backend raised them; anything else is wrapped verbatim.
#[cfg(feature = "store")]
impl From<olai_store::Error> for Error {
    fn from(e: olai_store::Error) -> Self {
        match e {
            olai_store::Error::NotFound => Error::NotFound,
            olai_store::Error::AlreadyExists => Error::AlreadyExists,
            olai_store::Error::Conflict => Error::Conflict,
            olai_store::Error::InvalidArgument(msg) => Error::InvalidArgument(msg),
            olai_store::Error::InvalidIdentifier(err) => Error::InvalidIdentifier(err),
            other => Error::ResourceStore(other),
        }
    }
}

impl Error {
    pub fn generic(msg: impl Into<String>) -> Self {
        Self::Generic(msg.into())
    }

    pub fn invalid_argument(msg: impl Into<String>) -> Self {
        Self::InvalidArgument(msg.into())
    }

    /// The server is not set up to serve the request (maps to HTTP `400`
    /// `FAILED_PRECONDITION`); `msg` is shown to the client.
    pub fn failed_precondition(msg: impl Into<String>) -> Self {
        Self::FailedPrecondition(msg.into())
    }

    /// The request could not be authenticated (maps to HTTP `401`).
    pub fn unauthenticated(msg: impl Into<String>) -> Self {
        Self::Unauthenticated(msg.into())
    }

    /// Returns a machine-readable error code matching the UC API spec.
    pub fn error_code(&self) -> &str {
        match self {
            Error::NotFound => "RESOURCE_NOT_FOUND",
            Error::AlreadyExists => "RESOURCE_ALREADY_EXISTS",
            Error::Conflict => "RESOURCE_CONFLICT",
            Error::FailedPrecondition(_) => "FAILED_PRECONDITION",
            Error::InvalidArgument(_) => "INVALID_PARAMETER_VALUE",
            Error::Unauthenticated(_) => "UNAUTHENTICATED",
            Error::InvalidIdentifier(_) => "INVALID_PARAMETER_VALUE",
            Error::InvalidTableLocation(_) => "INVALID_PARAMETER_VALUE",
            Error::InvalidUrl(_) => "INVALID_PARAMETER_VALUE",
            Error::SerDe(_) => "INTERNAL_ERROR",
            Error::Generic(_) => "INTERNAL_ERROR",
            // Common store variants are flattened onto the native ones by
            // `From<olai_store::Error>`; only the residual (Generic/SerDe) reach here.
            #[cfg(feature = "store")]
            Error::ResourceStore(_) => "INTERNAL_ERROR",
        }
    }
}

#[cfg(feature = "axum")]
impl Error {
    /// Maps this error to an HTTP status and a client-facing message.
    ///
    /// Shared by downstream `IntoResponse` impls (e.g. the server) so the
    /// status/message table for common variants lives in one place. Callers
    /// remain responsible for composing the `error_code` and wrapping the result
    /// in their own `ErrorResponse` body.
    ///
    /// An [`Error::InvalidArgument`] returns its own reason: it describes the
    /// request, so the client may see it. Every other variant returns a fixed
    /// message, so no server-side detail leaks; the detail is only logged.
    pub fn response_parts(&self) -> (http::StatusCode, &str) {
        use http::StatusCode;

        const INTERNAL: &str = "The request is not handled correctly due to a server error.";
        const INVALID: &str = "Invalid argument provided in the request.";
        const NOT_FOUND: &str = "The requested resource does not exist.";
        const ALREADY_EXISTS: &str = "The resource already exists.";
        const CONFLICT: &str = "The request conflicts with the current resource state.";
        const UNAUTHENTICATED: &str = "The request could not be authenticated.";
        const FAILED_PRECONDITION: &str = "The server is not set up to serve this request.";

        match self {
            Error::NotFound => (StatusCode::NOT_FOUND, NOT_FOUND),
            Error::Unauthenticated(msg) => {
                tracing::error!("Unauthenticated: {msg}");
                (StatusCode::UNAUTHORIZED, UNAUTHENTICATED)
            }
            Error::AlreadyExists => (StatusCode::CONFLICT, ALREADY_EXISTS),
            Error::Conflict => (StatusCode::CONFLICT, CONFLICT),
            // The specific message is returned by the handlers' response layer.
            Error::FailedPrecondition(msg) => {
                tracing::warn!("Failed precondition: {msg}");
                (StatusCode::BAD_REQUEST, FAILED_PRECONDITION)
            }
            Error::InvalidArgument(msg) => {
                tracing::warn!("Invalid argument: {msg}");
                (StatusCode::BAD_REQUEST, msg)
            }
            Error::InvalidIdentifier(e) => {
                tracing::error!("Invalid identifier: {e}");
                (StatusCode::BAD_REQUEST, INVALID)
            }
            Error::InvalidTableLocation(loc) => {
                tracing::error!("Invalid table location: {loc}");
                (StatusCode::BAD_REQUEST, INVALID)
            }
            Error::InvalidUrl(e) => {
                tracing::error!("Invalid URL: {e}");
                (StatusCode::BAD_REQUEST, INVALID)
            }
            Error::SerDe(e) => {
                tracing::error!("Serialization error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL)
            }
            Error::Generic(msg) => {
                tracing::error!("Generic common error: {msg}");
                (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL)
            }
            // Common store variants are flattened onto the native ones by
            // `From<olai_store::Error>`; only the residual (Generic/SerDe) reach here.
            #[cfg(feature = "store")]
            Error::ResourceStore(e) => {
                tracing::error!("Resource store error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, INTERNAL)
            }
        }
    }
}

#[cfg(all(test, feature = "axum"))]
mod tests {
    use http::StatusCode;

    use super::Error;

    #[test]
    fn invalid_argument_returns_its_reason() {
        let err = Error::invalid_argument("unknown principal 'x'");
        let (status, message) = err.response_parts();
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(message, "unknown principal 'x'");
    }

    #[test]
    fn other_errors_keep_their_generic_message() {
        let internal = "The request is not handled correctly due to a server error.";
        let invalid = "Invalid argument provided in the request.";
        for (err, status, expected) in [
            (
                Error::generic("db at 10.0.0.1 down"),
                StatusCode::INTERNAL_SERVER_ERROR,
                internal,
            ),
            (
                Error::InvalidTableLocation("s3://secret-bucket/x".into()),
                StatusCode::BAD_REQUEST,
                invalid,
            ),
            (
                Error::unauthenticated("token for alice expired"),
                StatusCode::UNAUTHORIZED,
                "The request could not be authenticated.",
            ),
        ] {
            let (got_status, message) = err.response_parts();
            assert_eq!(got_status, status, "{err:?}");
            assert_eq!(message, expected, "{err:?}");
        }
    }
}
