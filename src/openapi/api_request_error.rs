use std::error::Error;

use http::StatusCode;
use thiserror::Error;

use super::models::err_resp::ErrResp;

#[derive(Debug, Error)]
pub enum ApiRequestError {
    #[error(transparent)]
    Transport(Box<dyn Error + Send + Sync>),
    #[error("failed to deserialize response body: {source}; raw body: {body}")]
    Deserialize {
        #[source]
        source: serde_json::Error,
        body: String,
    },
    #[error("api error response (status {status}): {body:?}")]
    Response { status: StatusCode, body: ErrResp },
}
