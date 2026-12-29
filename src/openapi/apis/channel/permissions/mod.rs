use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod channel_permissions;
mod channel_roles_permissions;
pub mod models;
mod put_channel_permissions;
mod put_channel_roles_permissions;

pub struct PermissionsApi {
    pub(crate) client: QQApiClient,
}

impl ChannelApis {
    pub fn permissions(&self) -> PermissionsApi {
        PermissionsApi {
            client: self.client.clone(),
        }
    }
}
