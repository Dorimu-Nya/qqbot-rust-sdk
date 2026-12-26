use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::DirectApi;

impl<C: HttpClient> DirectApi<C> {
    pub async fn retract_dm_message(
        &self,
        guild_id: &str,
        message_id: &str,
        options: Option<&super::super::models::delete_message_options::DeleteMessageOptions>,
    ) -> Result<(), ApiRequestError> {
        let guild_id = utf8_percent_encode(guild_id, NON_ALPHANUMERIC);
        let message_id = utf8_percent_encode(message_id, NON_ALPHANUMERIC);
        let path = format!("dms/{guild_id}/messages/{message_id}");
        let mut query = Vec::new();
        if let Some(hidetip) = options.and_then(|options| options.hidetip) {
            query.push(("hidetip", hidetip.to_string()));
        }

        self.client
            .request::<serde_json::Value, ()>(&path, Method::DELETE, Some(&query), None)
            .await
    }
}
