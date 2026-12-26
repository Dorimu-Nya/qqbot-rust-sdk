use http::Method;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::super::api::{ApiRequestError, HttpClient};
use super::GroupApis;

/// 机器人管理员权限项及群主授权状态
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_bot_state.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BotPermissionItem {
    /// 权限项：`remove_member` / `recall_others_message` / `at_all_members`
    #[serde(default)]
    pub permission: Option<String>,
    /// 群主是否授权机器人使用该项
    #[serde(default)]
    pub group_authorized: Option<bool>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// 机器人在指定群中的状态信息
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_bot_state.get.html>
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GroupBotState {
    /// 机器人的 OpenID
    #[serde(default)]
    pub member_openid: Option<String>,
    /// 入群时间戳（RFC3339 格式）
    #[serde(default)]
    pub joined_at: Option<String>,
    /// 是否接收主动推送。`true`: 接受主动推送
    #[serde(default)]
    pub allow_proactive_msg: Option<bool>,
    /// 接受消息的类型：`all`、`only_mention`、`mention_and_context`
    #[serde(default)]
    pub recv_msg_setting: Option<String>,
    /// 群成员角色：`member`-普通成员，`owner`-群主，`admin`-管理员
    #[serde(default)]
    pub member_role: Option<String>,
    /// 机器人管理员权限项及群主授权状态
    #[serde(default)]
    pub admin_permissions: Vec<BotPermissionItem>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl<C: HttpClient> GroupApis<C> {
    /// 获取机器人群内状态
    ///
    /// 获取机器人在指定群中的状态信息。
    ///
    /// HTTP: `GET /v2/groups/{group_openid}/bot_state`
    ///
    /// 接口频率限制: 30 QPS
    ///
    /// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/api/v2_groups_group_openid_bot_state.get.html>
    pub async fn get_bot_state(
        &self,
        group_openid: &str,
    ) -> Result<GroupBotState, ApiRequestError> {
        let group_openid = utf8_percent_encode(group_openid, NON_ALPHANUMERIC);
        let path = format!("v2/groups/{group_openid}/bot_state");

        self.client
            .request::<serde_json::Value, GroupBotState>(&path, Method::GET, None, None)
            .await
    }
}
