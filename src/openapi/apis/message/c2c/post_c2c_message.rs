use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::C2cApi;

impl<C: HttpClient> C2cApi<C> {
    pub async fn post_c2c_message(
        &self,
        openid: &str,
        body: &super::super::models::send_message_request::SendMessageRequest,
    ) -> Result<
        super::super::models::send_message_response::SendMessageResponse,
        ApiRequestError,
    > {
        let openid = utf8_percent_encode(openid, NON_ALPHANUMERIC);
        let path = format!("v2/users/{openid}/messages");

        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
