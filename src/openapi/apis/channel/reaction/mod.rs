use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod create_message_reaction;
mod delete_own_message_reaction;
mod get_message_reaction_users;
pub mod models;

pub struct ReactionApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> ChannelApis<C> {
    pub fn reaction(&self) -> ReactionApi<C> {
        ReactionApi {
            client: self.client.clone(),
        }
    }
}
