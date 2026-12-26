use super::super::super::api::QQApiClient;
use super::GuildApis;

mod get_api_permissions;
pub mod models;
mod require_api_permissions;

pub struct PermissionsApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> GuildApis<C> {
    pub fn permissions(&self) -> PermissionsApi<C> {
        PermissionsApi {
            client: self.client.clone(),
        }
    }
}
