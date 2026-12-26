use std::error::Error;

use http::StatusCode;

use super::models::err_resp::ErrResp;

#[derive(Debug)]
pub enum ApiRequestError {
    Transport(Box<dyn Error + Send + Sync>),
    Response { status: StatusCode, body: ErrResp },
}
