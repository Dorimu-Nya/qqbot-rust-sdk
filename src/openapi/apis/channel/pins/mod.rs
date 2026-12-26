use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod add_pins;
mod delete_pins;
mod get_pins;
pub mod models;

pub struct PinsApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> ChannelApis<C> {
    pub fn pins(&self) -> PinsApi<C> {
        PinsApi {
            client: self.client.clone(),
        }
    }
}
