use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::super::models::channel::Channel;
use super::ChannelApi;

impl<C: HttpClient> ChannelApi<C> {
    pub async fn channels(&self, guild_id: &str) -> Result<Vec<Channel>, ApiRequestError> {
        let path = format!("guilds/{guild_id}/channels");
        self.client
            .request::<serde_json::Value, Vec<Channel>>(&path, Method::GET, None, None)
            .await
    }
}
