use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::super::super::super::models::channel::Channel;
use super::models::create_channel_request::CreateChannelRequest;
use super::ChannelApi;

impl ChannelApi {
    pub async fn post_channel(
        &self,
        guild_id: &str,
        body: &CreateChannelRequest,
    ) -> Result<Channel, ApiRequestError> {
        let path = format!("guilds/{guild_id}/channels");
        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
