use super::super::super::api::QQApiClient;
use super::MessageApis;

mod post_c2c_message;
pub mod post_c2c_stream_message;
mod retract_c2c_message;

pub struct C2cApi {
    pub(crate) client: QQApiClient,
}

impl MessageApis {
    pub fn c2c(&self) -> C2cApi {
        C2cApi {
            client: self.client.clone(),
        }
    }
}
