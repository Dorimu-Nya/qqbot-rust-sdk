#![cfg(feature = "events")]

use qqbot_rust_sdk::events::group::event::GroupEvent;
use qqbot_rust_sdk::events::payload::event::Event;
use qqbot_rust_sdk::events::payload::payload::DispatchPayload;

#[test]
fn deserializes_group_add_robot_dispatch_payload() {
    let json = r#"{
        "op": 0,
        "id": "GROUP_ADD_ROBOT:0a018cfd-e5f1-4179-83f6-e5cb88837b4c",
        "d": {
            "timestamp": 1786417565,
            "group_openid": "94C6ADF2932C56B0DAE1706706AB9538",
            "member_openid": "D2901E9E6CB413A66568F732895F6903"
        },
        "t": "GROUP_ADD_ROBOT"
    }"#;

    let payload: DispatchPayload = serde_json::from_str(json).unwrap();

    match payload.event {
        Event::GroupEvent(GroupEvent::GroupAddRobot(event)) => {
            assert_eq!(event.timestamp, 1_786_417_565);
            assert_eq!(event.group_openid, "94C6ADF2932C56B0DAE1706706AB9538");
            assert_eq!(event.member_openid, "D2901E9E6CB413A66568F732895F6903");
        }
        event => panic!("unexpected event: {event:?}"),
    }
}

#[test]
fn serializes_group_add_robot_with_platform_event_name() {
    let event =
        GroupEvent::GroupAddRobot(qqbot_rust_sdk::events::group::models::GroupAddRobotEvent {
            timestamp: 1_786_417_565,
            group_openid: "94C6ADF2932C56B0DAE1706706AB9538".to_string(),
            member_openid: "D2901E9E6CB413A66568F732895F6903".to_string(),
            union_group_openid: None,
        });

    let json = serde_json::to_value(event).unwrap();

    assert_eq!(json["t"], "GROUP_ADD_ROBOT");
}

#[test]
fn deserializes_new_group_events() {
    let cases = [
        serde_json::json!({
            "op": 0,
            "id": "id1",
            "t": "GROUP_BOT_PROACTIVE_MSG_CHANGE",
            "d": {
                "timestamp": 1796119332,
                "group_openid": "G1",
                "bot_openid": "B1",
                "op_member_openid": "O1",
                "allow_proactive_msg": false,
                "previous_allow_proactive_msg": true
            }
        }),
        serde_json::json!({
            "op": 0,
            "id": "id2",
            "t": "GROUP_BOT_RECV_SCOPE_CHANGE",
            "d": {
                "timestamp": 1796119332,
                "group_openid": "G1",
                "bot_openid": "B1",
                "op_member_openid": "O1",
                "recv_msg_setting": "all",
                "previous_recv_msg_setting": "only_mention"
            }
        }),
        serde_json::json!({
            "op": 0,
            "id": "id3",
            "t": "GROUP_MEMBER_ROLE_CHANGE",
            "d": {
                "timestamp": 1796119332,
                "group_openid": "G1",
                "member_openid": "B1",
                "op_member_openid": "O1",
                "member_role": "admin",
                "previous_member_role": "member",
                "admin_permissions": [
                    { "permission": "remove_member", "group_authorized": true }
                ]
            }
        }),
        serde_json::json!({
            "op": 0,
            "id": "id4",
            "t": "GROUP_BOT_PERMISSION_CHANGE",
            "d": {
                "timestamp": 1796119332,
                "group_openid": "G1",
                "bot_openid": "B1",
                "op_member_openid": "O1",
                "changes": [
                    { "permission": "recall_others_message", "enabled": true }
                ]
            }
        }),
        serde_json::json!({
            "op": 0,
            "id": "id5",
            "t": "GROUP_JOIN_REQUEST",
            "d": {
                "group_openid": "G1",
                "join_request_id": "REQ1",
                "member_openid": "M1",
                "username": "bob",
                "apply_at": "2026-08-05T17:32:52+08:00",
                "apply_source": "self_apply",
                "verify_info": {
                    "method": "verify_message",
                    "verify_message": "hi"
                },
                "auto_approved": {
                    "strategy_id": "st_1"
                }
            }
        }),
        serde_json::json!({
            "op": 0,
            "id": "id6",
            "t": "GROUP_MEMBER_ADD",
            "d": {
                "timestamp": 1784276757,
                "group_openid": "G1",
                "member_openid": "M1",
                "union_group_openid": "UG1"
            }
        }),
        serde_json::json!({
            "op": 0,
            "id": "id7",
            "t": "GROUP_MEMBER_REMOVE",
            "d": {
                "timestamp": 1784276759,
                "group_openid": "G1",
                "member_openid": "M1",
                "user_openid": "U1",
                "union_group_openid": "UG1"
            }
        }),
    ];

    let payloads: Vec<DispatchPayload> = cases
        .into_iter()
        .map(|v| serde_json::from_value(v).unwrap())
        .collect();

    assert!(matches!(
        &payloads[0].event,
        Event::GroupEvent(GroupEvent::GroupBotProactiveMsgChange(e)) if !e.allow_proactive_msg && e.previous_allow_proactive_msg
    ));
    assert!(matches!(
        &payloads[1].event,
        Event::GroupEvent(GroupEvent::GroupBotRecvScopeChange(e)) if e.recv_msg_setting == "all"
    ));
    assert!(matches!(
        &payloads[2].event,
        Event::GroupEvent(GroupEvent::GroupMemberRoleChange(e)) if e.admin_permissions.len() == 1
    ));
    assert!(matches!(
        &payloads[3].event,
        Event::GroupEvent(GroupEvent::GroupBotPermissionChange(e)) if e.changes.len() == 1 && e.changes[0].enabled
    ));
    assert!(matches!(
        &payloads[4].event,
        Event::GroupEvent(GroupEvent::GroupJoinRequest(e)) if e.auto_approved.as_ref().and_then(|a| a.strategy_id.as_deref()) == Some("st_1")
    ));
    assert!(matches!(
        &payloads[5].event,
        Event::GroupEvent(GroupEvent::GroupMemberAdd(e)) if e.union_group_openid.as_deref() == Some("UG1")
    ));
    assert!(matches!(
        &payloads[6].event,
        Event::GroupEvent(GroupEvent::GroupMemberRemove(e)) if e.user_openid.as_deref() == Some("U1") && e.union_group_openid.as_deref() == Some("UG1")
    ));
}

#[test]
fn deserializes_group_and_c2c_nudge_and_new_fields() {
    let group_payload: DispatchPayload = serde_json::from_value(serde_json::json!({
        "op": 0,
        "id": "g_nudge",
        "t": "GROUP_AT_MESSAGE_CREATE",
        "d": {
            "id": "ROBOT1.0_x",
            "content": "小华戳了戳你",
            "timestamp": "2026-12-24T21:53:39+08:00",
            "author": {
                "id": "M1",
                "username": "小华",
                "avatar": "https://example.com/a.png",
                "member_openid": "M1",
                "member_nickname": "群昵称",
                "union_openid": "U1"
            },
            "group_openid": "G1",
            "message_type": 104,
            "nudge": {
                "from": { "id": "M1", "member_openid": "M1", "member_nickname": "群昵称" },
                "to": { "id": "B1", "member_openid": "B1", "bot": true, "is_you": true },
                "action": "戳一戳"
            },
            "union_group_openid": "UG1"
        }
    }))
    .unwrap();

    match group_payload.event {
        Event::GroupEvent(GroupEvent::GroupAtMessageCreate(msg)) => {
            assert_eq!(msg.union_group_openid.as_deref(), Some("UG1"));
            assert_eq!(
                msg.author.user.avatar.as_deref(),
                Some("https://example.com/a.png")
            );
            assert_eq!(msg.author.member_nickname.as_deref(), Some("群昵称"));
            let nudge = msg.nudge.unwrap();
            assert_eq!(nudge.action.as_deref(), Some("戳一戳"));
            assert_eq!(nudge.to.unwrap().is_you, Some(true));
        }
        other => panic!("unexpected event: {other:?}"),
    }

    let c2c_payload: DispatchPayload = serde_json::from_value(serde_json::json!({
        "op": 0,
        "id": "c_nudge",
        "t": "C2C_MESSAGE_CREATE",
        "d": {
            "id": "ROBOT1.0_y",
            "content": "小华戳了戳你",
            "timestamp": "2026-12-24T21:50:16+08:00",
            "author": {
                "id": "U1",
                "username": "小华",
                "avatar": "https://example.com/b.png",
                "user_openid": "U1",
                "union_openid": "UU1"
            },
            "message_type": 104,
            "nudge": {
                "from": { "id": "U1", "user_openid": "U1" },
                "to": { "id": "B1", "user_openid": "B1" },
                "action": "戳一戳"
            }
        }
    }))
    .unwrap();

    match c2c_payload.event {
        Event::C2cEvent(qqbot_rust_sdk::events::c2c::event::C2cEvent::C2cMessageCreate(msg)) => {
            assert_eq!(
                msg.author.user.avatar.as_deref(),
                Some("https://example.com/b.png")
            );
            assert_eq!(msg.nudge.unwrap().action.as_deref(), Some("戳一戳"));
        }
        other => panic!("unexpected event: {other:?}"),
    }
}
