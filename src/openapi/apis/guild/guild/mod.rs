use super::super::super::api::QQApiClient;
use super::GuildApis;

mod guild;

pub struct GuildApi {
    pub(crate) client: QQApiClient,
}

impl GuildApis {
    pub fn guild(&self) -> GuildApi {
        GuildApi {
            client: self.client.clone(),
        }
    }
}
