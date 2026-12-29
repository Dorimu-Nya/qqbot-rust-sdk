use super::super::super::api::QQApiClient;
use super::MessageApis;

mod post_direct_message;
mod retract_dm_message;

pub struct DirectApi {
    pub(crate) client: QQApiClient,
}

impl MessageApis {
    pub fn direct(&self) -> DirectApi {
        DirectApi {
            client: self.client.clone(),
        }
    }
}
