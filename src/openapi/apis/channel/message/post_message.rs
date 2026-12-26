use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::message::models::send_message_request::SendMessageRequest;
use super::super::super::message::models::send_message_response::SendMessageResponse;
use super::MessageApi;

impl<C: HttpClient> MessageApi<C> {
    pub async fn post_message(
        &self,
        channel_id: &str,
        body: &SendMessageRequest,
    ) -> Result<SendMessageResponse, ApiRequestError> {
        let path = format!("channels/{channel_id}/messages");
        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
