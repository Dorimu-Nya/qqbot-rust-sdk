use super::super::super::api::QQApiClient;
use super::MessageApis;

mod post_group_message;
mod retract_group_message;

pub struct GroupApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> MessageApis<C> {
    pub fn group(&self) -> GroupApi<C> {
        GroupApi {
            client: self.client.clone(),
        }
    }
}
