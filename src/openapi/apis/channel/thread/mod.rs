use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod create_thread;
mod delete_thread;
mod get_thread;
mod list_threads;
pub mod models;

pub struct ThreadApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> ChannelApis<C> {
    pub fn thread(&self) -> ThreadApi<C> {
        ThreadApi {
            client: self.client.clone(),
        }
    }
}
