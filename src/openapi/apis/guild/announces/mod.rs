use super::super::super::api::QQApiClient;
use super::GuildApis;

mod clean_channel_announces;
mod clean_guild_announces;
mod create_channel_announces;
mod create_guild_announces;
mod delete_channel_announces;
mod delete_guild_announces;
pub mod models;

pub struct AnnouncesApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> GuildApis<C> {
    pub fn announces(&self) -> AnnouncesApi<C> {
        AnnouncesApi {
            client: self.client.clone(),
        }
    }
}
