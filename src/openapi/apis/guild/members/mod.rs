use super::super::super::api::QQApiClient;
use super::GuildApis;

mod delete_guild_member;
mod guild_member;
mod guild_members;
pub mod models;

pub struct MembersApi {
    pub(crate) client: QQApiClient,
}

impl GuildApis {
    pub fn members(&self) -> MembersApi {
        MembersApi {
            client: self.client.clone(),
        }
    }
}
