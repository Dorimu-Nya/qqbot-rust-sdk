use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::threads_list_response::ThreadsListResponse;
use super::ThreadApi;

impl<C: HttpClient> ThreadApi<C> {
    pub async fn list_threads(
        &self,
        channel_id: &str,
    ) -> Result<ThreadsListResponse, ApiRequestError> {
        let path = format!("channels/{channel_id}/threads");
        self.client
            .request::<serde_json::Value, ThreadsListResponse>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
