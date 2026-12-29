use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::models::channel_permissions::ChannelPermissions;
use super::PermissionsApi;

impl PermissionsApi {
    pub async fn channel_permissions(
        &self,
        channel_id: &str,
        user_id: &str,
    ) -> Result<ChannelPermissions, ApiRequestError> {
        let path = format!("channels/{channel_id}/members/{user_id}/permissions");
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
