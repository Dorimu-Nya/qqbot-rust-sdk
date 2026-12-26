use super::super::api::QQApiClient;

pub mod c2c;
pub mod direct;
pub mod group;
pub mod media;
pub mod media_image;
pub mod models;

pub struct MessageApis<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> QQApiClient<C> {
    pub fn message(&self) -> MessageApis<C> {
        MessageApis {
            client: self.clone(),
        }
    }
}
