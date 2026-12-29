use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::AnnouncesApi;

impl AnnouncesApi {
    #[deprecated(note = "频道公告接口已下线")]
    pub async fn delete_guild_announces(
        &self,
        guild_id: &str,
        message_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("guilds/{guild_id}/announces/{message_id}");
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
