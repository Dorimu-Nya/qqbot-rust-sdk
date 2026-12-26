use super::super::super::api::QQApiClient;
use super::MessageApis;

mod post_c2c_message;
pub mod post_c2c_stream_message;
mod retract_c2c_message;

pub struct C2cApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> MessageApis<C> {
    pub fn c2c(&self) -> C2cApi<C> {
        C2cApi {
            client: self.client.clone(),
        }
    }
}
