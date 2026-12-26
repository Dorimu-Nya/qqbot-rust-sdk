use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::api_permissions_response::ApiPermissionsResponse;
use super::PermissionsApi;

impl<C: HttpClient> PermissionsApi<C> {
    pub async fn get_api_permissions(
        &self,
        guild_id: &str,
    ) -> Result<ApiPermissionsResponse, ApiRequestError> {
        let path = format!("guilds/{guild_id}/api_permission");
        self.client
            .request::<serde_json::Value, ApiPermissionsResponse>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
