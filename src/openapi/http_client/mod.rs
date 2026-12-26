use std::error::Error;
use std::future::Future;

use http::{Request, Response};
use serde::de::DeserializeOwned;
use serde::Serialize;
use thiserror::Error;

#[cfg(feature = "reqwest")]
pub mod reqwest;

#[derive(Debug, Error)]
pub enum HttpClientError<E> {
    #[error(transparent)]
    Transport(E),
    #[error("failed to deserialize response body: {source}; raw body: {body}")]
    Deserialize {
        #[source]
        source: serde_json::Error,
        body: String,
    },
}

pub trait HttpClient: Send + Sync {
    type Error: Error + Send + Sync + 'static;

    fn send<Req, Resp, Err>(
        &self,
        request: Request<Req>,
    ) -> impl Future<Output = Result<Response<Result<Resp, Err>>, HttpClientError<Self::Error>>> + Send
    where
        Req: Serialize + Send,
        Resp: DeserializeOwned,
        Err: DeserializeOwned;
}
