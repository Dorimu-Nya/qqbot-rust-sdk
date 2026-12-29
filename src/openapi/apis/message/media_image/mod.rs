use super::super::super::api::QQApiClient;
use super::MessageApis;

pub mod complete;
mod delete;
pub mod list;
pub mod prepare;

pub struct MediaImageApi {
    pub(crate) client: QQApiClient,
}

impl MessageApis {
    pub fn media_image(&self) -> MediaImageApi {
        MediaImageApi {
            client: self.client.clone(),
        }
    }
}
