use super::super::super::api::QQApiClient;
use super::MessageApis;

mod post_group_message;
mod retract_group_message;

pub struct GroupApi {
    pub(crate) client: QQApiClient,
}

impl MessageApis {
    pub fn group(&self) -> GroupApi {
        GroupApi {
            client: self.client.clone(),
        }
    }
}
