use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::super::super::super::models::member::Member;
use super::AudioApi;

impl AudioApi {
    pub async fn list_voice_channel_members(
        &self,
        channel_id: &str,
    ) -> Result<Vec<Member>, ApiRequestError> {
        let path = format!("channels/{channel_id}/voice/members");
        self.client
            .request::<serde_json::Value, Vec<Member>>(&path, Method::GET, None, None)
            .await
    }
}
