use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::message_setting::MessageSetting;
use super::SettingsApi;

impl<C: HttpClient> SettingsApi<C> {
    pub async fn get_message_setting(
        &self,
        guild_id: &str,
    ) -> Result<MessageSetting, ApiRequestError> {
        let path = format!("guilds/{guild_id}/message/setting");
        self.client
            .request::<serde_json::Value, MessageSetting>(&path, Method::GET, None, None)
            .await
    }
}
