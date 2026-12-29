use std::error::Error;
use std::future::Future;
use std::pin::Pin;

use http::{Request, Response};

#[cfg(feature = "reqwest")]
pub mod reqwest;

pub trait HttpClient: Send + Sync {
    type Error: Error + Send + Sync + 'static;

    fn send(
        &self,
        request: Request<Option<Vec<u8>>>,
    ) -> impl Future<Output = Result<Response<Vec<u8>>, Self::Error>> + Send;
}

pub(crate) type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub(crate) trait DynHttpClient: Send + Sync {
    fn send_boxed(
        &self,
        request: Request<Option<Vec<u8>>>,
    ) -> BoxFuture<'_, Result<Response<Vec<u8>>, Box<dyn Error + Send + Sync>>>;
}

impl<C: HttpClient> DynHttpClient for C {
    fn send_boxed(
        &self,
        request: Request<Option<Vec<u8>>>,
    ) -> BoxFuture<'_, Result<Response<Vec<u8>>, Box<dyn Error + Send + Sync>>> {
        Box::pin(async move {
            self.send(request)
                .await
                .map_err(|err| Box::new(err) as Box<dyn Error + Send + Sync>)
        })
    }
}
