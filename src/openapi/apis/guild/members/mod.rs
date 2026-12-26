use super::super::super::api::QQApiClient;
use super::GuildApis;

mod delete_guild_member;
mod guild_member;
mod guild_members;
pub mod models;

pub struct MembersApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> GuildApis<C> {
    pub fn members(&self) -> MembersApi<C> {
        MembersApi {
            client: self.client.clone(),
        }
    }
}
