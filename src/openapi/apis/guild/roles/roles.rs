use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::models::guild_roles_response::GuildRolesResponse;
use super::RolesApi;

impl RolesApi {
    pub async fn roles(
        &self,
        guild_id: &str,
    ) -> Result<GuildRolesResponse, ApiRequestError> {
        let path = format!("guilds/{guild_id}/roles");
        self.client
            .request::<serde_json::Value, GuildRolesResponse>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
