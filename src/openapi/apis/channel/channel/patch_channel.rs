use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::super::super::super::models::channel::Channel;
use super::models::update_channel_request::UpdateChannelRequest;
use super::ChannelApi;

impl ChannelApi {
    pub async fn patch_channel(
        &self,
        channel_id: &str,
        body: &UpdateChannelRequest,
    ) -> Result<Channel, ApiRequestError> {
        let path = format!("channels/{channel_id}");
        self.client
            .request(&path, Method::PATCH, None, Some(body))
            .await
    }
}
