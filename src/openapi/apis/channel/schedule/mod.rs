use super::super::super::api::QQApiClient;
use super::ChannelApis;

mod create_schedule;
mod delete_schedule;
mod get_schedule;
mod list_schedules;
pub mod models;
mod modify_schedule;

pub struct ScheduleApi<C> {
    pub(crate) client: QQApiClient<C>,
}

impl<C> ChannelApis<C> {
    #[deprecated(note = "频道日程相关接口已下线（20261223）")]
    pub fn schedule(&self) -> ScheduleApi<C> {
        ScheduleApi {
            client: self.client.clone(),
        }
    }
}
