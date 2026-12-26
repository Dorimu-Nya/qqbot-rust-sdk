use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::message::models::delete_message_options::DeleteMessageOptions;
use super::MessageApi;

impl<C: HttpClient> MessageApi<C> {
    pub async fn retract_message(
        &self,
        channel_id: &str,
        message_id: &str,
        options: Option<&DeleteMessageOptions>,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let path = format!("channels/{channel_id}/messages/{message_id}");
        let mut query = Vec::new();
        if let Some(hidetip) = options.and_then(|options| options.hidetip) {
            query.push(("hidetip", hidetip.to_string()));
        }
        self.client
            .request::<serde_json::Value, serde_json::Value>(
                &path,
                Method::DELETE,
                Some(&query),
                None,
            )
            .await
    }
}
