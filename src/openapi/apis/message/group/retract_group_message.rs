use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApi;

impl<C: HttpClient> GroupApi<C> {
    pub async fn retract_group_message(
        &self,
        group_openid: &str,
        message_id: &str,
    ) -> Result<(), ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let message_id = utf8_percent_encode(message_id, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/messages/{message_id}");

        self.client
            .request::<serde_json::Value, ()>(&path, Method::DELETE, None, None)
            .await
    }
}
