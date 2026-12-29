use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::super::super::super::models::channel::Channel;
use super::ChannelApi;

impl ChannelApi {
    pub async fn channel(&self, channel_id: &str) -> Result<Channel, ApiRequestError> {
        let path = format!("channels/{channel_id}");
        self.client
            .request::<serde_json::Value, Channel>(&path, Method::GET, None, None)
            .await
    }
}
