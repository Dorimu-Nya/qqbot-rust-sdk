use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::C2cApi;

impl<C: HttpClient> C2cApi<C> {
    pub async fn retract_c2c_message(
        &self,
        openid: &str,
        message_id: &str,
    ) -> Result<(), ApiRequestError> {
        let openid = utf8_percent_encode(openid, NON_ALPHANUMERIC);
        let message_id = utf8_percent_encode(message_id, NON_ALPHANUMERIC);
        let path = format!("v2/users/{openid}/messages/{message_id}");

        self.client
            .request::<serde_json::Value, ()>(&path, Method::DELETE, None, None)
            .await
    }
}
