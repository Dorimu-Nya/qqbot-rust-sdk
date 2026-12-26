use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::thread_detail_response::ThreadDetailResponse;
use super::ThreadApi;

impl<C: HttpClient> ThreadApi<C> {
    pub async fn get_thread(
        &self,
        channel_id: &str,
        thread_id: &str,
    ) -> Result<ThreadDetailResponse, ApiRequestError> {
        let path = format!("channels/{channel_id}/threads/{thread_id}");
        self.client
            .request::<serde_json::Value, ThreadDetailResponse>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
