use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::role_members_response::RoleMembersResponse;
use super::RolesApi;

impl<C: HttpClient> RolesApi<C> {
    pub async fn guild_role_members(
        &self,
        guild_id: &str,
        role_id: &str,
        start_index: Option<&str>,
        limit: Option<u32>,
    ) -> Result<RoleMembersResponse, ApiRequestError> {
        let path = format!("guilds/{guild_id}/roles/{role_id}/members");
        let mut query = Vec::new();
        if let Some(start_index) = start_index {
            query.push(("start_index", start_index.to_owned()));
        }
        if let Some(limit) = limit {
            query.push(("limit", limit.to_string()));
        }

        self.client
            .request::<serde_json::Value, RoleMembersResponse>(
                &path,
                Method::GET,
                Some(&query),
                None,
            )
            .await
    }
}
