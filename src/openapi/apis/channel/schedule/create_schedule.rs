use http::Method;

use super::super::super::super::api::{ApiRequestError, HttpClient};
use super::models::schedule::Schedule;
use super::models::upsert_schedule_request::UpsertScheduleRequest;
use super::ScheduleApi;

impl<C: HttpClient> ScheduleApi<C> {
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
