use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::PinsApi;

impl PinsApi {
    pub async fn delete_pins(
        &self,
        channel_id: &str,
        message_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}/pins/{message_id}");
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
