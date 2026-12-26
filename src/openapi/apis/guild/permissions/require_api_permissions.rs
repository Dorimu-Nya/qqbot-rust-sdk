use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::api_permission_demand::ApiPermissionDemand;
use super::models::create_api_permission_demand_request::CreateApiPermissionDemandRequest;
use super::PermissionsApi;

impl<C: HttpClient> PermissionsApi<C> {
    pub async fn require_api_permissions(
        &self,
        guild_id: &str,
        body: &CreateApiPermissionDemandRequest,
    ) -> Result<ApiPermissionDemand, ApiRequestError> {
        let path = format!("guilds/{guild_id}/api_permission/demand");
        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
