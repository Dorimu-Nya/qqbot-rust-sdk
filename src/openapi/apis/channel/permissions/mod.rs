use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod channel_permissions;
mod channel_roles_permissions;
pub mod models;
mod put_channel_permissions;
mod put_channel_roles_permissions;

pub struct PermissionsApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> ChannelApis<C> {
    pub fn permissions(&self) -> PermissionsApi<C> {
        PermissionsApi {
            client: self.client.clone(),
        }
    }
}
