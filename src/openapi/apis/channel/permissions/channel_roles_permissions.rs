use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::channel_permissions::ChannelPermissions;
use super::PermissionsApi;

impl<C: HttpClient> PermissionsApi<C> {
    pub async fn channel_roles_permissions(
        &self,
        channel_id: &str,
        role_id: &str,
    ) -> Result<ChannelPermissions, ApiRequestError> {
        let path = format!("channels/{channel_id}/roles/{role_id}/permissions");
        self.client
            .request::<serde_json::Value, ChannelPermissions>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
