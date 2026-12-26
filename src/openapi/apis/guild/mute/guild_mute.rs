use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::guild_mute_request::GuildMuteRequest;
use super::MuteApi;

impl<C: HttpClient> MuteApi<C> {
    pub async fn guild_mute(
        &self,
        guild_id: &str,
        body: &GuildMuteRequest,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("guilds/{guild_id}/mute");
        self.client
            .request(&path, Method::PATCH, None, Some(body))
            .await
    }
}
