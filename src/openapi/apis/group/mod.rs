use super::super::api::QQApiClient;

mod batch_remove_members;
mod get_group_member;
mod get_group_members;
mod get_member_blacklist;
pub mod models;
mod post_member_blacklist;

pub struct GroupApis<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> QQApiClient<C> {
    pub fn group(&self) -> GroupApis<C> {
        GroupApis {
            client: self.clone(),
        }
    }
}
