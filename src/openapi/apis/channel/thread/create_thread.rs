use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::create_thread_request::CreateThreadRequest;
use super::models::create_thread_response::CreateThreadResponse;
use super::ThreadApi;

impl<C: HttpClient> ThreadApi<C> {
    pub async fn create_thread(
        &self,
        channel_id: &str,
        body: &CreateThreadRequest,
    ) -> Result<CreateThreadResponse, ApiRequestError> {
        let path = format!("channels/{channel_id}/threads");
        self.client
            .request(&path, Method::PUT, None, Some(body))
            .await
    }
}
