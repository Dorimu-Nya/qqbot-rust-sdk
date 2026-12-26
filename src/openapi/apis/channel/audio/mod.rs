use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod delete_mic;
mod list_voice_channel_members;
pub mod post_audio;
mod put_mic;

pub struct AudioApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> ChannelApis<C> {
    pub fn audio(&self) -> AudioApi<C> {
        AudioApi {
            client: self.client.clone(),
        }
    }
}
