use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

/// 定时禁言规则
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MuteScheduleRule {
    /// 任务 ID，用于标记此定时禁言任务
    #[serde(default)]
    pub task_id: Option<String>,
    /// 禁言开始时间（RFC3339 格式）
    #[serde(default)]
    pub start_at: Option<String>,
    /// 禁言结束时间（RFC3339 格式）
    #[serde(default)]
    pub end_at: Option<String>,
    /// 此规则是否启用
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 周期禁言规则
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MuteRecurringRule {
    /// 任务 ID，用于标记此周期禁言规则
    #[serde(default)]
    pub task_id: Option<String>,
    /// 生效星期几列表，取值 1~7（1=周一，7=周日）
    #[serde(default)]
    pub weekdays: Vec<u8>,
    /// 时段开始时间，格式 HH:mm（北京时间）
    #[serde(default)]
    pub start_time: Option<String>,
    /// 时段结束时间，格式 HH:mm（北京时间）；若小于 `start_time` 表示跨天到次日
    #[serde(default)]
    pub end_time: Option<String>,
    /// 此规则是否启用
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 群级禁言规则（全员禁言配置）
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GlobalMuteRule {
    /// 全员禁言模式：`none` 未开启，`always` 始终禁言，`schedule` 定时禁言
    #[serde(default)]
    pub mode: Option<String>,
    /// 定时禁言规则列表
    #[serde(default)]
    pub schedule_rules: Vec<MuteScheduleRule>,
    /// 周期禁言规则列表
    #[serde(default)]
    pub recurring_rules: Vec<MuteRecurringRule>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 被禁言成员状态
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemberMuteState {
    /// 被禁言成员的 OpenID
    #[serde(default)]
    pub member_openid: Option<String>,
    /// 禁言到期时间（RFC3339 格式）
    #[serde(default)]
    pub mute_expire_at: Option<String>,
    /// 被禁言成员的昵称
    #[serde(default)]
    pub username: Option<String>,
    /// 用户在应用/开放平台下的统一标识（如有）
    #[serde(default)]
    pub union_openid: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 查询群禁言状态响应
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RestrictChatSettingResponse {
    /// 群级禁言规则（全员禁言配置）
    #[serde(default)]
    pub global_rule: Option<GlobalMuteRule>,
    /// 当前处于禁言中的用户列表（不含已过期）
    #[serde(default)]
    pub members: Vec<MemberMuteState>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> GroupApis<C> {
    /// 查询群禁言状态
    ///
    /// 查询群禁言状态，包含全员禁言模式与成员级禁言列表。机器人需拥有群管理员身份。
    ///
    /// HTTP: `GET /v2/groups/{group_openid}/restrict_chat_setting`
    ///
    /// 接口频率限制: 30 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.get.html>
    pub async fn get_restrict_chat_setting(
        &self,
        group_openid: &str,
    ) -> Result<RestrictChatSettingResponse, ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/restrict_chat_setting");

        self.client
            .request::<serde_json::Value, RestrictChatSettingResponse>(
                &path,
                Method::GET,
                None,
                None,
            )
            .await
    }
}
