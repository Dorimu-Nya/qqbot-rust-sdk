use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::pins_message::PinsMessage;
use super::PinsApi;

impl<C: HttpClient> PinsApi<C> {
    pub async fn add_pins(
        &self,
        channel_id: &str,
        message_id: &str,
    ) -> Result<PinsMessage, ApiRequestError> {
        let path = format!("channels/{channel_id}/pins/{message_id}");
        self.client
            .request::<serde_json::Value, PinsMessage>(&path, Method::PUT, None, None)
            .await
    }
}
