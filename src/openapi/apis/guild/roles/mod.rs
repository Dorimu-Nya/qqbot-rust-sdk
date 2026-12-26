use super::super::super::api::QQApiClient;
use super::GuildApis;

mod delete_role;
mod guild_role_members;
mod member_add_role;
mod member_delete_role;
pub mod models;
mod patch_role;
mod post_role;
mod roles;

pub struct RolesApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> GuildApis<C> {
    pub fn roles(&self) -> RolesApi<C> {
        RolesApi {
            client: self.client.clone(),
        }
    }
}
