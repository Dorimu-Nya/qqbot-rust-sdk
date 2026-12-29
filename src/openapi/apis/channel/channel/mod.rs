use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod channel;
mod delete_channel;
pub mod models;
mod online_nums;
mod patch_channel;

pub struct ChannelApi {
    pub(crate) client: QQApiClient,
}

impl ChannelApis {
    pub fn channel(&self) -> ChannelApi {
        ChannelApi {
            client: self.client.clone(),
        }
    }
}
