use super::super::super::api::QQApiClient;
use super::GuildApis;

mod guild_mute;
mod member_mute;
pub mod models;
mod multi_member_mute;

pub struct MuteApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> GuildApis<C> {
    pub fn mute(&self) -> MuteApi<C> {
        MuteApi {
            client: self.client.clone(),
        }
    }
}
