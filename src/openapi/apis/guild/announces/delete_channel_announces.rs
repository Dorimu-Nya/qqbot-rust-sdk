use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::AnnouncesApi;

impl<C: HttpClient> AnnouncesApi<C> {
    pub async fn delete_channel_announces(
        &self,
        channel_id: &str,
        message_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}/announces/{message_id}");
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
