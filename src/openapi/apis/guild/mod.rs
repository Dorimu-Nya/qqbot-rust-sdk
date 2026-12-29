use super::super::api::QQApiClient;

pub mod announces;
pub mod channel;
pub mod guild;
pub mod members;
pub mod mute;
pub mod permissions;
pub mod roles;
pub mod settings;

pub struct GuildApis {
    pub(crate) client: QQApiClient,
}

impl QQApiClient {
    pub fn guild(&self) -> GuildApis {
        GuildApis {
            client: self.clone(),
        }
    }
}
