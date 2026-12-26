use super::super::super::api::QQApiClient;
use super::MessageApis;

pub mod models;
mod upload_c2c_media;
mod upload_group_media;

pub struct MediaApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> MessageApis<C> {
    pub fn media(&self) -> MediaApi<C> {
        MediaApi {
            client: self.client.clone(),
        }
    }
}
