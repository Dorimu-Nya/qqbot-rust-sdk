use std::error::Error;
use std::future::Future;

use http::{Request, Response};
use serde::de::DeserializeOwned;
use serde::Serialize;

#[cfg(feature = "reqwest")]
pub mod reqwest;

pub trait HttpClient: Send + Sync {
    type Error: Error + Send + Sync + 'static;

    fn send<Req, Resp, Err>(
        &self,
        request: Request<Req>,
    ) -> impl Future<Output = Result<Response<Result<Resp, Err>>, Self::Error>> + Send
    where
        Req: Serialize + Send,
        Resp: DeserializeOwned,
        Err: DeserializeOwned;
}
