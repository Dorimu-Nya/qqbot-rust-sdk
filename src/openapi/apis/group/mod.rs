use std::sync::Arc;

use super::super::api::QQApiClient;
use super::super::api_request::ApiRequest;

mod batch_remove_members;
mod get_group_member;
mod get_group_members;
mod get_member_blacklist;
pub mod models;
mod post_member_blacklist;

pub struct GroupApis {
    pub(crate) request: Arc<dyn ApiRequest>,
}

impl QQApiClient {
    pub fn group(&self) -> GroupApis {
        GroupApis {
            request: Arc::clone(&self.request),
        }
    }
}
