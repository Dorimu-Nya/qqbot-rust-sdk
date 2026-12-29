use super::super::super::api::QQApiClient;
use super::MessageApis;

pub mod models;
mod upload_c2c_media;
mod upload_group_media;

pub struct MediaApi {
    pub(crate) client: QQApiClient,
}

impl MessageApis {
    pub fn media(&self) -> MediaApi {
        MediaApi {
            client: self.client.clone(),
        }
    }
}
