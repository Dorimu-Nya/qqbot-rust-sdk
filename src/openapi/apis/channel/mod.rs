use super::super::api::QQApiClient;

pub mod audio;
pub mod channel;
pub mod message;
pub mod permissions;
pub mod pins;
pub mod reaction;
pub mod schedule;
pub mod thread;

pub struct ChannelApis<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> QQApiClient<C> {
    pub fn channel(&self) -> ChannelApis<C> {
        ChannelApis {
            client: self.clone(),
        }
    }
}
