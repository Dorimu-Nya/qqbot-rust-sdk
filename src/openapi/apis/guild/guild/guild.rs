use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::super::super::super::models::guild::Guild;
use super::GuildApi;

impl<C: HttpClient> GuildApi<C> {
    pub async fn guild(&self, guild_id: &str) -> Result<Guild, ApiRequestError> {
        let path = format!("guilds/{guild_id}");
        self.client
            .request::<serde_json::Value, Guild>(&path, Method::GET, None, None)
            .await
    }
}
