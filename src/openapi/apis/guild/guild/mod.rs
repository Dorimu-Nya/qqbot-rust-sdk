use super::super::super::api::QQApiClient;
use super::GuildApis;

mod guild;

pub struct GuildApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> GuildApis<C> {
    pub fn guild(&self) -> GuildApi<C> {
        GuildApi {
            client: self.client.clone(),
        }
    }
}
