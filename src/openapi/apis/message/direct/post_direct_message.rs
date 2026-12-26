use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::DirectApi;

impl<C: HttpClient> DirectApi<C> {
    pub async fn post_direct_message(
        &self,
        guild_id: &str,
        body: &super::super::models::send_message_request::SendMessageRequest,
    ) -> Result<
        super::super::models::send_message_response::SendMessageResponse,
        ApiRequestError,
    > {
        let guild_id = utf8_percent_encode(guild_id, NON_ALPHANUMERIC);
        let path = format!("dms/{guild_id}/messages");

        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
