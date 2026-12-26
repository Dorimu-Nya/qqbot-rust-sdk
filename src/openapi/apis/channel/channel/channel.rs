use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::super::models::channel::Channel;
use super::ChannelApi;

impl<C: HttpClient> ChannelApi<C> {
    pub async fn channel(&self, channel_id: &str) -> Result<Channel, ApiRequestError> {
        let path = format!("channels/{channel_id}");
        self.client
            .request::<serde_json::Value, Channel>(&path, Method::GET, None, None)
            .await
    }
}
