use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::models::create_role_request::CreateRoleRequest;
use super::models::create_role_response::CreateRoleResponse;
use super::RolesApi;

impl RolesApi {
    pub async fn post_role(
        &self,
        guild_id: &str,
        body: &CreateRoleRequest,
    ) -> Result<CreateRoleResponse, ApiRequestError> {
        let path = format!("guilds/{guild_id}/roles");
        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
