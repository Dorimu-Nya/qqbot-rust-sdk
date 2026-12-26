use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::pins_message::PinsMessage;
use super::PinsApi;

impl<C: HttpClient> PinsApi<C> {
    pub async fn get_pins(
        &self,
        channel_id: &str,
    ) -> Result<PinsMessage, ApiRequestError> {
        let path = format!("channels/{channel_id}/pins");
        self.client
            .request::<serde_json::Value, PinsMessage>(&path, Method::GET, None, None)
            .await
    }
}
