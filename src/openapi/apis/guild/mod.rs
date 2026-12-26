use super::super::api::QQApiClient;

pub mod announces;
pub mod channel;
pub mod guild;
pub mod members;
pub mod mute;
pub mod permissions;
pub mod roles;
pub mod settings;

pub struct GuildApis<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> QQApiClient<C> {
    pub fn guild(&self) -> GuildApis<C> {
        GuildApis {
            client: self.clone(),
        }
    }
}
