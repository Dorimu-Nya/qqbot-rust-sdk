use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::models::schedule::Schedule;
use super::ScheduleApi;

impl ScheduleApi {
    #[deprecated(note = "频道日程相关接口已下线（20261223）")]
    pub async fn get_schedule(
        &self,
        channel_id: &str,
        schedule_id: &str,
    ) -> Result<Schedule, ApiRequestError> {
        let path = format!("channels/{channel_id}/schedules/{schedule_id}");
        self.client
            .request::<serde_json::Value, Schedule>(&path, Method::GET, None, None)
            .await
    }
}
