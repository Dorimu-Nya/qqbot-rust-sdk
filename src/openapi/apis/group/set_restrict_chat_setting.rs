use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

/// 群成员禁言操作类型
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.post.html>
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MemberMuteOp {
    /// 增加禁言
    Add,
    /// 更新禁言到期时间
    Update,
    /// 解除禁言
    Del,
}

/// 单个成员禁言设置
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetMemberMuteState {
    /// 操作类型：`add` 增加禁言，`update` 更新禁言到期时间，`del` 解除禁言
    pub op: MemberMuteOp,
    /// 被禁言成员的 OpenID（增加/更新时仅能操作普通成员）
    pub member_openid: String,
    /// 禁言到期时间（RFC3339 格式）；`op=del` 时可不传或传空串表示立即解除禁言
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mute_expire_at: Option<String>,
}

/// 设置群成员禁言请求体
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.post.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetRestrictChatSettingRequest {
    /// 用户禁言列表；单次设置不能超过 20 个
    pub members: Vec<SetMemberMuteState>,
}

impl<C: HttpClient> GroupApis<C> {
    /// 设置群成员禁言
    ///
    /// 设置群成员级禁言。机器人需拥有群管理员身份，最大禁言时长为 30 天。
    ///
    /// HTTP: `POST /v2/groups/{group_openid}/restrict_chat_setting`
    ///
    /// 接口频率限制: 60 QPM
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_restrict_chat_setting.post.html>
    pub async fn set_restrict_chat_setting(
        &self,
        group_openid: &str,
        body: &SetRestrictChatSettingRequest,
    ) -> Result<serde_json::Value, ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/restrict_chat_setting");

        self.client
            .request(&path, Method::POST, None, Some(body))
            .await
    }
}
