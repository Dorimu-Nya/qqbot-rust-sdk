use super::super::api::QQApiClient;

pub mod c2c;
pub mod direct;
pub mod group;
pub mod media;
pub mod media_image;
pub mod models;

pub struct MessageApis {
    pub(crate) client: QQApiClient,
}

impl QQApiClient {
    pub fn message(&self) -> MessageApis {
        MessageApis {
            client: self.clone(),
        }
    }
}
