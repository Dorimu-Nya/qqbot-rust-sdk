use super::super::super::api::QQApiClient;
use super::MessageApis;

mod post_direct_message;
mod retract_dm_message;

pub struct DirectApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> MessageApis<C> {
    pub fn direct(&self) -> DirectApi<C> {
        DirectApi {
            client: self.client.clone(),
        }
    }
}
