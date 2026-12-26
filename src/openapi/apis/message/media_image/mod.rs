use super::super::super::api::QQApiClient;
use super::MessageApis;

pub mod complete;
mod delete;
pub mod list;
pub mod prepare;

pub struct MediaImageApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> MessageApis<C> {
    pub fn media_image(&self) -> MediaImageApi<C> {
        MediaImageApi {
            client: self.client.clone(),
        }
    }
}
