use super::super::api::QQApiClient;

pub mod approve_join_request;
mod batch_remove_members;
pub mod get_bot_state;
pub mod get_group_announces;
pub mod get_group_info;
mod get_group_member;
mod get_group_members;
pub mod get_join_request_list;
mod get_member_blacklist;
pub mod get_restrict_chat_setting;
pub mod join_approval_strategy;
pub mod models;
mod post_member_blacklist;
pub mod set_restrict_chat_setting;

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
