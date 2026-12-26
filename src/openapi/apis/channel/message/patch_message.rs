use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::message::models::send_message_response::SendMessageResponse;
use super::models::update_message_request::UpdateMessageRequest;
use super::MessageApi;

impl<C: HttpClient> MessageApi<C> {
    pub async fn patch_message(
        &self,
        channel_id: &str,
        message_id: &str,
        body: &UpdateMessageRequest,
    ) -> Result<SendMessageResponse, ApiRequestError> {
        let path = format!("channels/{channel_id}/messages/{message_id}");
        self.client
            .request(&path, Method::PATCH, None, Some(body))
            .await
    }
}
