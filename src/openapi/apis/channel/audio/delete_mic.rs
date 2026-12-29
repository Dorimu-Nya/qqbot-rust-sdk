use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::AudioApi;

impl AudioApi {
    pub async fn delete_mic(
        &self,
        channel_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}/mic");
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
