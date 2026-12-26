use super::super::super::api::QQApiClient;
use super::GuildApis;

mod get_message_setting;
pub mod models;

pub struct SettingsApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> GuildApis<C> {
    pub fn settings(&self) -> SettingsApi<C> {
        SettingsApi {
            client: self.client.clone(),
        }
    }
}
