use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::ThreadApi;

impl<C: HttpClient> ThreadApi<C> {
    pub async fn delete_thread(
        &self,
        channel_id: &str,
        thread_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}/threads/{thread_id}");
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
