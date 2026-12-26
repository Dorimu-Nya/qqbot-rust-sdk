use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::ReactionApi;

impl<C: HttpClient> ReactionApi<C> {
    pub async fn delete_own_message_reaction(
        &self,
        channel_id: &str,
        message_id: &str,
        reaction_type: u32,
        reaction_id: &str,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let reaction_id = utf8_percent_encode(reaction_id, NON_ALPHANUMERIC);
        let path = format!(
            "channels/{channel_id}/messages/{message_id}/reactions/{reaction_type}/{reaction_id}"
        );
        self.client
            .request::<serde_json::Value, serde_json::Value>(
                &path,
                Method::DELETE,
                None,
                None,
            )
            .await
    }
}
