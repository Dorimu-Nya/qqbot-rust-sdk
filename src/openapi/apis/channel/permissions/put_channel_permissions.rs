use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::modify_channel_permissions_request::ModifyChannelPermissionsRequest;
use super::PermissionsApi;

impl<C: HttpClient> PermissionsApi<C> {
    pub async fn put_channel_permissions(
        &self,
        channel_id: &str,
        user_id: &str,
        body: &ModifyChannelPermissionsRequest,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}/members/{user_id}/permissions");
        self.client
            .request(&path, Method::PUT, None, Some(body))
            .await
    }
}
