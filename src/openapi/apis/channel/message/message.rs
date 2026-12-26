use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::message::Message;
use super::MessageApi;

impl<C: HttpClient> MessageApi<C> {
    pub async fn message(
        &self,
        channel_id: &str,
        message_id: &str,
    ) -> Result<Message, ApiRequestError> {
        let path = format!("channels/{channel_id}/messages/{message_id}");
        self.client
            .request::<serde_json::Value, Message>(&path, Method::GET, None, None)
            .await
    }
}
