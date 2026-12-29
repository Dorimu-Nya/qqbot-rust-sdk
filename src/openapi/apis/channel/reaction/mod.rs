use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod create_message_reaction;
mod delete_own_message_reaction;
mod get_message_reaction_users;
pub mod models;

pub struct ReactionApi {
    pub(crate) client: QQApiClient,
}

impl ChannelApis {
    pub fn reaction(&self) -> ReactionApi {
        ReactionApi {
            client: self.client.clone(),
        }
    }
}
