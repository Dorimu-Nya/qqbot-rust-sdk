use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::RolesApi;

impl<C: HttpClient> RolesApi<C> {
    pub async fn delete_role(
        &self,
        guild_id: &str,
        role_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("guilds/{guild_id}/roles/{role_id}");
        self.client
            .request::<serde_json::Value, serde_json::Value>(
                &path,
                Method::DELETE,
                None,
                None,
            )
            .await
    }
}
