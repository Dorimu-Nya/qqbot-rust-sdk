use super::super::super::api::QQApiClient;
use super::GuildApis;

mod channels;
pub mod models;
mod post_channel;

pub struct ChannelApi {
    pub(crate) client: QQApiClient,
}

impl GuildApis {
    pub fn channel(&self) -> ChannelApi {
        ChannelApi {
            client: self.client.clone(),
        }
    }
}
