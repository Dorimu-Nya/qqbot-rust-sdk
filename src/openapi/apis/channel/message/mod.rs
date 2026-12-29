use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod message;
pub mod models;
mod patch_message;
mod post_message;
mod retract_message;

pub struct MessageApi {
    pub(crate) client: QQApiClient,
}

impl ChannelApis {
    pub fn message(&self) -> MessageApi {
        MessageApi {
            client: self.client.clone(),
        }
    }
}
