use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::models::online_nums_response::OnlineNumsResponse;
use super::ChannelApi;

impl ChannelApi {
    pub async fn online_nums(
        &self,
        channel_id: &str,
    ) -> Result<OnlineNumsResponse, ApiRequestError> {
        let path = format!("channels/{channel_id}/online_nums");
        self.client
            .request::<serde_json::Value, OnlineNumsResponse>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
