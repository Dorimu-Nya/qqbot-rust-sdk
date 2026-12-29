use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::ChannelApi;

impl ChannelApi {
    pub async fn delete_channel(
        &self,
        channel_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}");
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
