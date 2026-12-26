use super::models::{
    GroupAddRobotEvent, GroupBotPermissionChangeEvent, GroupBotProactiveMsgChangeEvent,
    GroupBotRecvScopeChangeEvent, GroupDelRobotEvent, GroupJoinRequestEvent, GroupMemberAddEvent,
    GroupMemberRemoveEvent, GroupMemberRoleChangeEvent, GroupMessage, GroupMsgRejectEvent,
};
use crate::events::event_kind;
use serde::{Deserialize, Serialize};

event_kind!(
    /// 群聊的事件类型列表
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(tag = "t", content = "d")]
    pub enum GroupEvent {
        /// 群@机器人消息
        ///
        /// 用户在群里@机器人发送消息时触发。这是机器人最常接收的事件。 content 字段已自动去除@机器人的前缀。
        #[serde(rename = "GROUP_AT_MESSAGE_CREATE")]
        GroupAtMessageCreate(GroupMessage),
        /// 群消息（全量模式）
        ///
        /// 当机器人开启了"接收所有消息"功能后，群里的每一条消息（不限于@机器人）都会推送此事件。各字段含义与 GROUP_AT_MESSAGE_CREATE 完全一致。
        #[serde(rename = "GROUP_MESSAGE_CREATE")]
        GroupMessageCreate(GroupMessage),
        /// 群添加机器人
        #[serde(rename = "GROUP_ADD_ROBOT")]
        GroupAddRobot(GroupAddRobotEvent),
        /// 群移除机器人
        #[serde(rename = "GROUP_DEL_ROBOT")]
        GroupDelRobot(GroupDelRobotEvent),
        /// 群开启消息推送
        #[deprecated(note = "已下线，请使用 GroupBotRecvScopeChange (GROUP_BOT_RECV_SCOPE_CHANGE)")]
        #[serde(rename = "GROUP_MSG_RECEIVE")]
        GroupMsgReceive(GroupAddRobotEvent),
        /// 群关闭消息推送
        #[deprecated(note = "已下线，请使用 GroupBotRecvScopeChange (GROUP_BOT_RECV_SCOPE_CHANGE)")]
        #[serde(rename = "GROUP_MSG_REJECT")]
        GroupMsgReject(GroupMsgRejectEvent),
        /// 机器人主动消息开关变更
        #[serde(rename = "GROUP_BOT_PROACTIVE_MSG_CHANGE")]
        GroupBotProactiveMsgChange(GroupBotProactiveMsgChangeEvent),
        /// 机器人接收消息范围变更
        #[serde(rename = "GROUP_BOT_RECV_SCOPE_CHANGE")]
        GroupBotRecvScopeChange(GroupBotRecvScopeChangeEvent),
        /// 群成员角色变更
        #[serde(rename = "GROUP_MEMBER_ROLE_CHANGE")]
        GroupMemberRoleChange(GroupMemberRoleChangeEvent),
        /// 机器人管理员权限变更
        #[serde(rename = "GROUP_BOT_PERMISSION_CHANGE")]
        GroupBotPermissionChange(GroupBotPermissionChangeEvent),
        /// 用户申请加群事件
        #[serde(rename = "GROUP_JOIN_REQUEST")]
        GroupJoinRequest(GroupJoinRequestEvent),
        /// 群成员加入
        #[serde(rename = "GROUP_MEMBER_ADD")]
        GroupMemberAdd(GroupMemberAddEvent),
        /// 群成员退出
        #[serde(rename = "GROUP_MEMBER_REMOVE")]
        GroupMemberRemove(GroupMemberRemoveEvent),
        /// 消息授权状态变更
        #[serde(rename = "SUBSCRIBE_MESSAGE_STATUS")]
        SubscribeMessageStatus,
    }
);
