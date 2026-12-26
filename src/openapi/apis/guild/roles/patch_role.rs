use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::update_role_request::UpdateRoleRequest;
use super::models::update_role_response::UpdateRoleResponse;
use super::RolesApi;

impl<C: HttpClient> RolesApi<C> {
    pub async fn patch_role(
        &self,
        guild_id: &str,
        role_id: &str,
        body: &UpdateRoleRequest,
    ) -> Result<UpdateRoleResponse, ApiRequestError> {
        let path = format!("guilds/{guild_id}/roles/{role_id}");
        self.client
            .request(&path, Method::PATCH, None, Some(body))
            .await
    }
}
