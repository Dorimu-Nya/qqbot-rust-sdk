use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod message;
pub mod models;
mod patch_message;
mod post_message;
mod retract_message;

pub struct MessageApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> ChannelApis<C> {
    pub fn message(&self) -> MessageApi<C> {
        MessageApi {
            client: self.client.clone(),
        }
    }
}
