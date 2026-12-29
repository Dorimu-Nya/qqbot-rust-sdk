use super::super::super::api::QQApiClient;
use super::GroupApis;

pub mod create_strategy;
mod delete_strategy;
mod execute_strategy;
pub mod list_strategies;
pub mod models;
pub mod update_strategy;
pub mod update_whitelist_users;

pub struct JoinApprovalStrategyApi {
    pub(crate) client: QQApiClient,
}

impl GroupApis {
    pub fn join_approval_strategy(&self) -> JoinApprovalStrategyApi {
        JoinApprovalStrategyApi {
            client: self.client.clone(),
        }
    }
}
