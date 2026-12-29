use super::super::super::api::QQApiClient;
use super::GuildApis;

mod guild_mute;
mod member_mute;
pub mod models;
mod multi_member_mute;

pub struct MuteApi {
    pub(crate) client: QQApiClient,
}

impl GuildApis {
    pub fn mute(&self) -> MuteApi {
        MuteApi {
            client: self.client.clone(),
        }
    }
}
