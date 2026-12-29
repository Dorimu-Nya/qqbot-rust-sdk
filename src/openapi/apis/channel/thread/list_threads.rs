use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::models::threads_list_response::ThreadsListResponse;
use super::ThreadApi;

impl ThreadApi {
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
