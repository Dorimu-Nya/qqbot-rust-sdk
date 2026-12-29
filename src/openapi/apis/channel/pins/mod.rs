use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod add_pins;
mod delete_pins;
mod get_pins;
pub mod models;

pub struct PinsApi {
    pub(crate) client: QQApiClient,
}

impl ChannelApis {
    pub fn pins(&self) -> PinsApi {
        PinsApi {
            client: self.client.clone(),
        }
    }
}
