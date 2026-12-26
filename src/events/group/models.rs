use super::super::common::MessageAttachment;
use crate::events::common::{ARKData, GroupUser, MessageScene, MsgElement};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
/// 群消息
///
/// at机器人和全量消息都是这个数据结构
///
/// 参考1: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_at_message_create.html>
///
/// 参考2: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_message_create.html>
pub struct GroupMessage {
    /// 平台方消息ID，可以用于被动消息发送
    pub id: String,
    /// 发送者
    pub author: GroupUser,
    /// 消息文本内容（已去除@机器人的前缀）
    pub content: Option<String>,
    /// 群 OpenID
    pub group_openid: String,
    /// 消息发送时间，RFC3339 格式
    pub timestamp: Option<String>,
    /// 消息内容类型
    pub message_type: i32,
    /// 消息场景上下文
    #[serde(default)]
    pub message_scene: MessageScene,
    /// 富媒体文件附件，文件类型："图片，语音，视频，文件"
    pub attachments: Option<Vec<MessageAttachment>>,
    /// 消息中@的用户列表
    pub mentions: Option<Vec<GroupMention>>,
    /// 结构化卡片消息数据
    pub ark_data: Option<ARKData>,
    /// 消息元素列表
    pub msg_elements: Option<Vec<MsgElement>>,
    /// 跨应用关联群 OpenID，当绑定了 3 方应用时有效
    #[serde(default)]
    pub union_group_openid: Option<String>,
    /// 戳一戳信息（仅 `message_type=104` 时返回）
    #[serde(default)]
    pub nudge: Option<GroupNudge>,
}

/// 群聊戳一戳用户信息
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_at_message_create.html>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupNudgeUser {
    /// 用户 OpenID，群聊等于 `member_openid`
    #[serde(default)]
    pub id: Option<String>,
    /// 用户名称
    #[serde(default)]
    pub username: Option<String>,
    /// 群成员 OpenID
    #[serde(default)]
    pub member_openid: Option<String>,
    /// 群昵称；未设置群昵称时回落为用户名称
    #[serde(default)]
    pub member_nickname: Option<String>,
    /// 用户统一 OpenID
    #[serde(default)]
    pub union_openid: Option<String>,
    /// 是否机器人
    #[serde(default)]
    pub bot: Option<bool>,
    /// 是否当前机器人自己
    #[serde(default)]
    pub is_you: Option<bool>,
}

/// 群聊戳一戳信息（`message_type = 104` 时返回）
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_at_message_create.html>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupNudge {
    /// 戳一戳发起者
    #[serde(default)]
    pub from: Option<GroupNudgeUser>,
    /// 戳一戳接收者
    #[serde(default)]
    pub to: Option<GroupNudgeUser>,
    /// 动作文案，当前默认是「戳一戳」
    #[serde(default)]
    pub action: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MentionScopeSingle {
    Single,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MentionScopeAll {
    All,
}
/// 被 @ 时的数据结构
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GroupMention {
    Single(GroupMentionUser),
    All(GroupMentionAll),
}

/// @单个用户时的结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMentionUser {
    /// 通用用户信息
    #[serde(flatten)]
    pub user: GroupUser,
    pub scope: MentionScopeSingle,
    pub is_you: bool,
}

/// @全体成员 时的结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMentionAll {
    pub username: String,
    pub scope: MentionScopeAll,
    pub is_you: bool,
}
// 吐槽一下上面这些文档里没有

#[derive(Debug, Clone, Serialize, Deserialize)]
/// 机器人加入群聊
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_add_robot.html>
pub struct GroupAddRobotEvent {
    /// 操作时间戳
    pub timestamp: i64,
    /// 群 openid
    pub group_openid: String,
    /// 操作成员 openid
    pub member_openid: String, // 这个字段实际接收到的和文档不一致
    /// 跨应用关联群 OpenID，当绑定了 3 方应用时有效
    #[serde(default)]
    pub union_group_openid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// 机器人退出群聊
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_del_robot.html>
pub struct GroupDelRobotEvent {
    /// 操作时间戳
    pub timestamp: i64,
    /// 群 openid
    pub group_openid: String,
    /// 操作成员 openid
    pub op_member_openid: String,
    /// 跨应用关联群 OpenID，当绑定了 3 方应用时有效
    #[serde(default)]
    pub union_group_openid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// 群聊消息接收关闭
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_msg_reject.html>
pub struct GroupMsgRejectEvent {
    /// 操作时间戳
    pub timestamp: i64,
    /// 群 openid
    pub group_openid: String,
    /// 操作成员 openid
    pub op_member_openid: String,
}

/// 机器人主动消息开关变更事件
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_bot_proactive_msg_change.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupBotProactiveMsgChangeEvent {
    /// 事件时间戳（秒）
    pub timestamp: i64,
    /// 群 OpenID
    pub group_openid: String,
    /// 机器人 OpenID
    pub bot_openid: String,
    /// 操作者 OpenID
    pub op_member_openid: String,
    /// 变更后是否允许主动消息
    pub allow_proactive_msg: bool,
    /// 变更前是否允许主动消息
    pub previous_allow_proactive_msg: bool,
}

/// 机器人接收消息范围变更事件
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_bot_recv_scope_change.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupBotRecvScopeChangeEvent {
    /// 事件时间戳（Unix 秒）
    pub timestamp: i64,
    /// 群 OpenID
    pub group_openid: String,
    /// 机器人 OpenID
    pub bot_openid: String,
    /// 操作者 OpenID
    pub op_member_openid: String,
    /// 变更后接收范围：`all` / `only_mention` / `mention_and_context`
    pub recv_msg_setting: String,
    /// 变更前接收范围
    pub previous_recv_msg_setting: String,
}

/// 机器人管理员权限项快照
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_member_role_change.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupBotPermissionItem {
    /// 权限项：`remove_member` / `recall_others_message` / `at_all_members`
    pub permission: String,
    /// 群主是否授权机器人使用该项
    pub group_authorized: bool,
}

/// 群成员角色变更事件
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_member_role_change.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMemberRoleChangeEvent {
    /// 事件时间戳（Unix 秒）
    pub timestamp: i64,
    /// 群 OpenID
    pub group_openid: String,
    /// 被变更成员的 OpenID
    pub member_openid: String,
    /// 操作者 OpenID
    pub op_member_openid: String,
    /// 变更后角色：`member` / `admin` / `owner`
    pub member_role: String,
    /// 变更前角色
    pub previous_member_role: String,
    /// 当前管理员权限快照（查询失败时为空）
    #[serde(default)]
    pub admin_permissions: Vec<GroupBotPermissionItem>,
}

/// 机器人管理员权限变更项
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_bot_permission_change.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupBotPermissionChangeItem {
    /// 权限项：`remove_member` / `recall_others_message` / `at_all_members`
    pub permission: String,
    /// 变更后是否开启
    pub enabled: bool,
}

/// 机器人管理员权限变更事件
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_bot_permission_change.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupBotPermissionChangeEvent {
    /// 事件时间戳（Unix 秒）
    pub timestamp: i64,
    /// 群 OpenID
    pub group_openid: String,
    /// 机器人 OpenID
    pub bot_openid: String,
    /// 操作者 OpenID
    pub op_member_openid: String,
    /// 本次变更的权限项列表
    #[serde(default)]
    pub changes: Vec<GroupBotPermissionChangeItem>,
}

/// 入群申请验证问答
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_join_request.html>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupJoinRequestReviewQA {
    /// 管理员设置的问题
    #[serde(default)]
    pub question: Option<String>,
    /// 申请人填写的答案
    #[serde(default)]
    pub answer: Option<String>,
}

/// 入群申请验证方式信息
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_join_request.html>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupJoinRequestVerifyInfo {
    /// 入群验证方式：`verify_message` / `admin_review_qa`
    #[serde(default)]
    pub method: Option<String>,
    /// 验证消息内容
    #[serde(default)]
    pub verify_message: Option<String>,
    /// 问答列表
    #[serde(default)]
    pub review_qa_list: Vec<GroupJoinRequestReviewQA>,
}

/// 自动审批通过的扩展信息
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_join_request.html>
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroupJoinRequestAutoApproved {
    /// 自动审批通过的策略 ID
    #[serde(default)]
    pub strategy_id: Option<String>,
}

/// 用户申请加群事件
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_join_request.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupJoinRequestEvent {
    /// 群 OpenID
    pub group_openid: String,
    /// 申请 ID，需要在审批接口回传
    pub join_request_id: String,
    /// 安全提示语
    #[serde(default)]
    pub risk_tips: Option<String>,
    /// 用户在应用/开放平台下的统一标识（如有）
    #[serde(default)]
    pub union_openid: Option<String>,
    /// 申请人 OpenID
    pub member_openid: String,
    /// 申请人昵称
    #[serde(default)]
    pub username: Option<String>,
    /// 申请时间戳（RFC3339 格式）
    #[serde(default)]
    pub apply_at: Option<String>,
    /// 申请来源：`self_apply` 主动申请，`invited` 被邀请
    #[serde(default)]
    pub apply_source: Option<String>,
    /// 邀请人 OpenID（`apply_source=invited` 时有效）
    #[serde(default)]
    pub invited_by: Option<String>,
    /// 是否为机器人账号
    #[serde(default)]
    pub bot: Option<bool>,
    /// 用户入群验证方式
    #[serde(default)]
    pub verify_info: Option<GroupJoinRequestVerifyInfo>,
    /// 自动审批通过的扩展信息
    #[serde(default)]
    pub auto_approved: Option<GroupJoinRequestAutoApproved>,
}

/// 群成员加入事件
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_member_add.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMemberAddEvent {
    /// 事件时间戳（Unix 秒）
    pub timestamp: i64,
    /// 群 OpenID
    pub group_openid: String,
    /// 新加入成员的 OpenID
    pub member_openid: String,
    /// 跨应用关联群 OpenID，当绑定了 3 方应用时有效
    #[serde(default)]
    pub union_group_openid: Option<String>,
}

/// 群成员退出事件
///
/// 参考: <https://bot.q.qq.com/wiki/develop/api-v2/autogen/event/group_member_remove.html>
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GroupMemberRemoveEvent {
    /// 事件时间戳（Unix 秒）
    pub timestamp: i64,
    /// 群 OpenID
    pub group_openid: String,
    /// 退出成员的 OpenID
    pub member_openid: String,
    /// 退出成员的用户 OpenID（可能为空）
    #[serde(default)]
    pub user_openid: Option<String>,
    /// 跨应用关联群 OpenID，当绑定了 3 方应用时有效
    #[serde(default)]
    pub union_group_openid: Option<String>,
}
