use http::Method;

use super::super::super::super::api::ApiRequestError;
use super::models::schedule::Schedule;
use super::models::upsert_schedule_request::UpsertScheduleRequest;
use super::ScheduleApi;

impl ScheduleApi {
    #[deprecated(note = "频道日程相关接口已下线（20261223）")]
    pub async fn create_schedule(
        &self,
        channel_id: &str,
        body: &UpsertScheduleRequest,
    ) -> Result<Schedule, ApiRequestError> {
        let path = format!("channels/{channel_id}/schedules");
        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
