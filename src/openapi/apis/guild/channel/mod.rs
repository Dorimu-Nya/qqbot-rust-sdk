use super::super::super::api::QQApiClient;
use super::GuildApis;

mod channels;
pub mod models;
mod post_channel;

pub struct ChannelApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> GuildApis<C> {
    pub fn channel(&self) -> ChannelApi<C> {
        ChannelApi {
            client: self.client.clone(),
        }
    }
}
