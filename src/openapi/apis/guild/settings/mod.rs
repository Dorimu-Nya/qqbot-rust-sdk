use super::super::super::api::QQApiClient;
use super::GuildApis;

mod get_message_setting;
pub mod models;

pub struct SettingsApi {
    pub(crate) client: QQApiClient,
}

impl GuildApis {
    pub fn settings(&self) -> SettingsApi {
        SettingsApi {
            client: self.client.clone(),
        }
    }
}
