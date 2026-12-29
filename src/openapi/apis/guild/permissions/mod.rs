use super::super::super::api::QQApiClient;
use super::GuildApis;

mod get_api_permissions;
pub mod models;
mod require_api_permissions;

pub struct PermissionsApi {
    pub(crate) client: QQApiClient,
}

impl GuildApis {
    pub fn permissions(&self) -> PermissionsApi {
        PermissionsApi {
            client: self.client.clone(),
        }
    }
}
