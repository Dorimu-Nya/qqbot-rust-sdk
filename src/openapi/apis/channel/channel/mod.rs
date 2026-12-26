use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod channel;
mod delete_channel;
pub mod models;
mod online_nums;
mod patch_channel;

pub struct ChannelApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> ChannelApis<C> {
    pub fn channel(&self) -> ChannelApi<C> {
        ChannelApi {
            client: self.client.clone(),
        }
    }
}
