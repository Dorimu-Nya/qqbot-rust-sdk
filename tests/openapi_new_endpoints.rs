#![cfg(feature = "openapi")]

use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

use http::{Method, Request, Response};
use qqbot_rust_sdk::openapi::api::QQApiClient;
use qqbot_rust_sdk::openapi::apis::group::approve_join_request::{
    ApproveJoinRequestBody, JoinRequestApprovalOp,
};
use qqbot_rust_sdk::openapi::apis::group::join_approval_strategy::create_strategy::CreateJoinApprovalStrategyRequest;
use qqbot_rust_sdk::openapi::apis::group::join_approval_strategy::models::strategy_enable::StrategyEnable;
use qqbot_rust_sdk::openapi::apis::group::join_approval_strategy::update_strategy::{
    StrategyGroupAction, StrategyGroupActionOp, UpdateJoinApprovalStrategyRequest,
};
use qqbot_rust_sdk::openapi::apis::group::join_approval_strategy::update_whitelist_users::{
    UpdateWhitelistUsersRequest, WhitelistUsersOp,
};
use qqbot_rust_sdk::openapi::apis::group::set_restrict_chat_setting::{
    MemberMuteOp, SetMemberMuteState, SetRestrictChatSettingRequest,
};
use qqbot_rust_sdk::openapi::apis::message::c2c::post_c2c_stream_message::{
    PostC2cStreamMessageRequest, StreamContentType, StreamInputMode, StreamInputState,
};
use qqbot_rust_sdk::openapi::apis::message::media_image::complete::CompleteMediaImageRequest;
use qqbot_rust_sdk::openapi::apis::message::media_image::prepare::PrepareMediaImageRequest;
use qqbot_rust_sdk::openapi::apis::message::models::input_notify::InputNotify;
use qqbot_rust_sdk::openapi::apis::message::models::message_card::MessageCard;
use qqbot_rust_sdk::openapi::apis::message::models::message_markdown::MessageMarkdown;
use qqbot_rust_sdk::openapi::apis::message::models::message_type::MessageType;
use qqbot_rust_sdk::openapi::apis::message::models::send_message_request::SendMessageRequest;
use qqbot_rust_sdk::openapi::apis::message::models::send_message_response::SendMessageResponse;
use qqbot_rust_sdk::openapi::apis::message::models::suggest_prompt::SuggestPrompt;
use qqbot_rust_sdk::openapi::apis::user::generate_url_link::GenerateUrlLinkRequest;
use qqbot_rust_sdk::openapi::constants::TOKEN_URL;
use qqbot_rust_sdk::openapi::http_client::{HttpClient, HttpClientError};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone)]
struct RecordedRequest {
    method: Method,
    uri: String,
    body: Option<Value>,
}

#[derive(Clone, Default)]
struct MockHttpClient {
    recorded: Arc<Mutex<Vec<RecordedRequest>>>,
    responses: Arc<Mutex<VecDeque<Value>>>,
}

impl MockHttpClient {
    fn new(responses: Vec<Value>) -> Self {
        Self {
            recorded: Arc::new(Mutex::new(Vec::new())),
            responses: Arc::new(Mutex::new(responses.into())),
        }
    }

    fn take_recorded(&self) -> Vec<RecordedRequest> {
        std::mem::take(&mut *self.recorded.lock().unwrap())
    }
}

impl HttpClient for MockHttpClient {
    type Error = std::io::Error;

    async fn send<Req, Resp, Err>(
        &self,
        request: Request<Req>,
    ) -> Result<Response<Result<Resp, Err>>, HttpClientError<Self::Error>>
    where
        Req: Serialize + Send,
        Resp: DeserializeOwned,
        Err: DeserializeOwned,
    {
        let method = request.method().clone();
        let uri = request.uri().to_string();
        let body = request.into_body();
        let body_value = serde_json::to_value(&body).ok().filter(|v| !v.is_null());

        let raw_resp = if uri == TOKEN_URL {
            json!({
                "access_token": "mock_token",
                "expires_in": 7200
            })
        } else {
            self.recorded.lock().unwrap().push(RecordedRequest {
                method,
                uri,
                body: body_value,
            });
            self.responses
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| json!({}))
        };

        let body_str = serde_json::to_string(&raw_resp).unwrap();
        let parsed = serde_json::from_str::<Resp>(&body_str).map_err(|source| {
            HttpClientError::Deserialize {
                source,
                body: body_str,
            }
        })?;
        Ok(Response::new(Ok(parsed)))
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    fn noop(_: *const ()) {}
    fn clone(data: *const ()) -> RawWaker {
        RawWaker::new(data, &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut future = Pin::from(Box::new(future));
    match future.as_mut().poll(&mut cx) {
        Poll::Ready(val) => val,
        Poll::Pending => panic!("mock future returned Pending unexpectedly"),
    }
}

fn make_client(responses: Vec<Value>) -> (QQApiClient<MockHttpClient>, MockHttpClient) {
    let mock = MockHttpClient::new(responses);
    let client = QQApiClient::new(mock.clone(), "app_id".to_owned(), "secret".to_owned());
    (client, mock)
}

#[test]
fn group_info_bot_state_and_announces() {
    let (client, mock) = make_client(vec![
        json!({
            "group_openid": "3E5D8A1F7B2C9E4D6A0F1B3C5D7E9F2A",
            "group_name": "读书分享会",
            "group_finger_memo": "每周共读一本好书",
            "group_class_text": "文化",
            "group_tags": ["阅读", "文学", "成长"],
            "group_member_num": 256,
            "union_group_openid": "UG_123",
            "owner_openid": "B5D2C8A1E4F6A2C8D0E2F4A6B8C0D2E4",
            "owner_union_openid": "U_9F3A7C21B4D5E6F7A8B9C0D1E2F3A4B5"
        }),
        json!({
            "member_openid": "7A3B9C1D5E2F4A6B8C0D1E3F5A7B9C2D",
            "joined_at": "2025-06-15T14:30:00+08:00",
            "allow_proactive_msg": false,
            "recv_msg_setting": "only_mention",
            "member_role": "admin",
            "admin_permissions": [
                { "permission": "remove_member", "group_authorized": true },
                { "permission": "at_all_members", "group_authorized": false }
            ]
        }),
        json!({
            "announces": [
                {
                    "content": "入群须知测试",
                    "publish_time": "2026-12-03T16:20:34+08:00",
                    "pinned": false,
                    "publisher_openid": "B5D2C8A1E4F6A2C8D0E2F4A6B8C0D2E4",
                    "publisher_name": "abcdef",
                    "read_count": 0,
                    "images": [],
                    "type": "instruction"
                }
            ],
            "next_cursor": "cur_1"
        }),
    ]);

    let info = block_on(client.group().get_group_info("GRP/1")).unwrap();
    assert_eq!(info.group_name.as_deref(), Some("读书分享会"));
    assert_eq!(info.union_group_openid.as_deref(), Some("UG_123"));
    assert_eq!(
        info.owner_openid.as_deref(),
        Some("B5D2C8A1E4F6A2C8D0E2F4A6B8C0D2E4")
    );
    assert_eq!(
        info.owner_union_openid.as_deref(),
        Some("U_9F3A7C21B4D5E6F7A8B9C0D1E2F3A4B5")
    );

    let state = block_on(client.group().get_bot_state("GRP1")).unwrap();
    assert_eq!(state.admin_permissions.len(), 2);
    assert_eq!(
        state.admin_permissions[0].permission.as_deref(),
        Some("remove_member")
    );
    assert_eq!(state.admin_permissions[0].group_authorized, Some(true));

    let announces = block_on(client.group().get_group_announces("GRP1", Some(""), Some(10)))
        .unwrap();
    assert_eq!(announces.announces.len(), 1);
    assert_eq!(
        announces.announces[0].announce_type.as_deref(),
        Some("instruction")
    );
    assert_eq!(announces.next_cursor.as_deref(), Some("cur_1"));

    let reqs = mock.take_recorded();
    assert_eq!(reqs[0].method, Method::GET);
    assert_eq!(reqs[0].uri, "https://api.bot.qq.com/v2/groups/GRP%2F1/info");
    assert!(reqs[1].uri.ends_with("/v2/groups/GRP1/bot_state"));
    assert!(reqs[2].uri.ends_with("/v2/groups/GRP1/announces?cursor=&limit=10"));
}

#[test]
fn group_mute_and_join_request_apis() {
    let (client, mock) = make_client(vec![
        json!({
            "global_rule": {
                "mode": "schedule",
                "schedule_rules": [{
                    "task_id": "task_1",
                    "start_at": "2026-07-22T10:44:00+08:00",
                    "end_at": "2026-07-22T11:44:00+08:00",
                    "enabled": false
                }],
                "recurring_rules": [{
                    "task_id": "task_2",
                    "weekdays": [1, 2, 3, 4, 5, 6, 7],
                    "start_time": "13:05",
                    "end_time": "14:05",
                    "enabled": true
                }]
            },
            "members": [{
                "member_openid": "MEM1",
                "mute_expire_at": "2026-08-05T11:23:04+08:00",
                "username": "alice",
                "union_openid": "U1"
            }]
        }),
        json!({}),
        json!({
            "list": [{
                "join_request_id": "req_1",
                "risk_tips": "",
                "union_openid": "U1",
                "member_openid": "MEM1",
                "username": "bob",
                "apply_at": "2026-08-05T14:19:09+08:00",
                "apply_source": "self_apply",
                "invited_by": "",
                "bot": false,
                "verify_info": {
                    "method": "admin_review_qa",
                    "verify_message": "",
                    "review_qa_list": [{ "question": "q", "answer": "a" }]
                }
            }],
            "next_cursor": "1785767153250497"
        }),
        json!({}),
    ]);

    let mute = block_on(client.group().get_restrict_chat_setting("GRP1")).unwrap();
    assert_eq!(mute.global_rule.unwrap().mode.as_deref(), Some("schedule"));
    assert_eq!(mute.members.len(), 1);

    block_on(client.group().set_restrict_chat_setting(
        "GRP1",
        &SetRestrictChatSettingRequest {
            members: vec![
                SetMemberMuteState {
                    op: MemberMuteOp::Add,
                    member_openid: "MEM1".to_owned(),
                    mute_expire_at: Some("2026-08-05T11:23:05+08:00".to_owned()),
                },
                SetMemberMuteState {
                    op: MemberMuteOp::Del,
                    member_openid: "MEM2".to_owned(),
                    mute_expire_at: None,
                },
            ],
        },
    ))
    .unwrap();

    let list = block_on(client.group().get_join_request_list("GRP1", None, Some(20))).unwrap();
    assert_eq!(list.list.len(), 1);
    assert_eq!(
        list.list[0].verify_info.as_ref().unwrap().review_qa_list[0]
            .answer
            .as_deref(),
        Some("a")
    );

    block_on(client.group().approve_join_request(
        "GRP1",
        "MEM1",
        &ApproveJoinRequestBody {
            op: JoinRequestApprovalOp::Decline,
            join_request_id: Some("req_1".to_owned()),
            reject_reason: Some("nope".to_owned()),
            add_to_member_blacklist: Some(true),
        },
    ))
    .unwrap();

    let reqs = mock.take_recorded();
    assert_eq!(reqs[0].method, Method::GET);
    assert!(reqs[0]
        .uri
        .ends_with("/v2/groups/GRP1/restrict_chat_setting"));
    assert_eq!(reqs[1].method, Method::POST);
    assert_eq!(reqs[1].body.as_ref().unwrap()["members"][0]["op"], "add");
    assert!(reqs[1].body.as_ref().unwrap()["members"][1]
        .get("mute_expire_at")
        .is_none());
    assert!(reqs[2]
        .uri
        .ends_with("/v2/groups/GRP1/join_request_list?limit=20"));
    assert_eq!(reqs[3].method, Method::POST);
    assert!(reqs[3]
        .uri
        .ends_with("/v2/groups/GRP1/approval_join_request/MEM1"));
    assert_eq!(reqs[3].body.as_ref().unwrap()["op"], "decline");
}

#[test]
fn join_approval_strategy_apis() {
    let (client, mock) = make_client(vec![
        json!({
            "strategies": [{
                "strategy_id": "st_1",
                "group_openids": [],
                "group_ids": ["10****499"],
                "whitelist_user_count": 2,
                "is_enable": "on",
                "expire_at": "2027-08-05T15:30:16+08:00"
            }],
            "next_cursor": ""
        }),
        json!({
            "strategy_id": "st_2",
            "is_enable": "on",
            "expire_at": "2027-08-05T15:30:16+08:00"
        }),
        json!({
            "is_enable": "off",
            "expire_at": "2027-08-05T15:30:16+08:00"
        }),
        json!({
            "strategy_id": "st_2",
            "whitelist_user_count": 2,
            "updated_at": "2026-08-05T15:45:28+08:00"
        }),
        json!({}),
        json!({}),
    ]);

    let api = client.group().join_approval_strategy();

    let listed = block_on(api.list_strategies(None, Some(20))).unwrap();
    assert_eq!(listed.strategies[0].group_ids, vec!["10****499"]);
    assert_eq!(listed.strategies[0].is_enable, Some(StrategyEnable::On));

    let created = block_on(api.create_strategy(&CreateJoinApprovalStrategyRequest {
        group_ids: Some(vec![123456]),
        is_enable: Some(StrategyEnable::On),
        ..Default::default()
    }))
    .unwrap();
    assert_eq!(created.strategy_id.as_deref(), Some("st_2"));

    let updated = block_on(api.update_strategy(
        "st_2",
        &UpdateJoinApprovalStrategyRequest {
            is_enable: Some(StrategyEnable::Off),
            group_action: Some(StrategyGroupAction {
                op: StrategyGroupActionOp::Add,
                group_openids: None,
                group_ids: Some(vec![789]),
            }),
            ..Default::default()
        },
    ))
    .unwrap();
    assert_eq!(updated.is_enable, Some(StrategyEnable::Off));

    let wl = block_on(api.update_whitelist_users(
        "st_2",
        &UpdateWhitelistUsersRequest {
            op: WhitelistUsersOp::Add,
            whitelist_users: vec!["1234567".to_owned(), "1234568".to_owned()],
        },
    ))
    .unwrap();
    assert_eq!(wl.whitelist_user_count, Some(2));

    block_on(api.execute_strategy("st_2")).unwrap();
    block_on(api.delete_strategy("st_2")).unwrap();

    let reqs = mock.take_recorded();
    assert!(reqs[0]
        .uri
        .ends_with("/v2/groups/join_approval_strategy?limit=20"));
    assert_eq!(reqs[1].method, Method::POST);
    assert!(reqs[1].body.as_ref().unwrap().get("group_openids").is_none());
    assert_eq!(reqs[2].method, Method::PATCH);
    assert!(reqs[2]
        .uri
        .ends_with("/v2/groups/join_approval_strategy/st%5F2"));
    assert_eq!(reqs[3].method, Method::POST);
    assert!(reqs[3]
        .uri
        .ends_with("/v2/groups/join_approval_strategy/st%5F2/whitelist_users"));
    assert_eq!(reqs[4].method, Method::POST);
    assert!(reqs[4]
        .uri
        .ends_with("/v2/groups/join_approval_strategy/st%5F2/execute"));
    assert_eq!(reqs[4].body, Some(json!({})));
    assert_eq!(reqs[5].method, Method::DELETE);
    assert!(reqs[5]
        .uri
        .ends_with("/v2/groups/join_approval_strategy/st%5F2"));
}

#[test]
fn user_info_and_generate_url_link() {
    let (client, mock) = make_client(vec![
        json!({
            "union_openid": "U_1",
            "username": "test",
            "allow_proactive_msg": true,
            "avatar": "https://example.com/avatar.png"
        }),
        json!({
            "data": {
                "url": "https://qun.qq.com/qunpro/robot/qunshare?data=xxx"
            }
        }),
    ]);

    let user = block_on(client.user().get_user_info("USR1")).unwrap();
    assert_eq!(user.username.as_deref(), Some("test"));
    assert_eq!(user.allow_proactive_msg, Some(true));

    let link = block_on(client.user().generate_url_link(&GenerateUrlLinkRequest {
        callback_data: Some("custom_data_123".to_owned()),
    }))
    .unwrap();
    assert_eq!(
        link.data.unwrap().url.as_deref(),
        Some("https://qun.qq.com/qunpro/robot/qunshare?data=xxx")
    );

    let reqs = mock.take_recorded();
    assert_eq!(reqs[0].method, Method::GET);
    assert!(reqs[0].uri.ends_with("/v2/users/USR1/info"));
    assert_eq!(reqs[1].method, Method::POST);
    assert!(reqs[1].uri.ends_with("/v2/generate_url_link"));
    assert_eq!(
        reqs[1].body.as_ref().unwrap()["callback_data"],
        "custom_data_123"
    );
}

#[test]
fn c2c_stream_message_and_media_image_apis() {
    let (client, mock) = make_client(vec![
        json!({
            "id": "stream_1",
            "timestamp": "2026-07-21T10:00:00+08:00",
            "ext_info": { "ref_idx": "REFIDX_1==" },
            "remain_msg_len": 100
        }),
        json!({
            "upload_id": "upload_1",
            "presigned_url": "https://example.com/upload",
            "expires_in": 3600
        }),
        json!({
            "image_id": "img_1",
            "url": "qqbot-media://image/v1/tok",
            "ttl": 7776000,
            "preview_url": "https://example.com/preview"
        }),
        json!({
            "images": [{
                "image_id": "img_1",
                "url": "qqbot-media://image/v1/tok",
                "file_name": "kline.png",
                "preview_url": "https://example.com/preview",
                "created_at": 1792051409,
                "expires_at": 1792656210
            }],
            "next_cursor": "",
            "total": 1
        }),
        json!({}),
    ]);

    let stream = block_on(client.message().c2c().post_c2c_stream_message(
        "USR1",
        &PostC2cStreamMessageRequest {
            input_mode: Some(StreamInputMode::Append),
            input_state: Some(StreamInputState::Completed),
            index: Some(2),
            content_type: Some(StreamContentType::Markdown),
            content_raw: Some(String::new()),
            stream_msg_id: Some("stream_1".to_owned()),
            suggest_prompt: Some(vec![SuggestPrompt {
                text: "继续展开讲讲".to_owned(),
            }]),
            ..Default::default()
        },
    ))
    .unwrap();
    assert_eq!(stream.id.as_deref(), Some("stream_1"));
    assert_eq!(
        stream.ext_info.unwrap().ref_idx.as_deref(),
        Some("REFIDX_1==")
    );
    assert_eq!(stream.remain_msg_len, Some(100));

    let media = client.message().media_image();
    let prepared = block_on(media.prepare(&PrepareMediaImageRequest {
        file_name: "kline.png".to_owned(),
        file_size: 40156,
        content_type: "image/png".to_owned(),
        md5: "e10adc3949ba59abbe56e057f20f883e".to_owned(),
        sha1: "d5c5d9b5b3d5d9e0a1b2c3d4e5f60718293a4b5c".to_owned(),
    }))
    .unwrap();
    assert_eq!(prepared.upload_id.as_deref(), Some("upload_1"));

    let completed = block_on(media.complete(&CompleteMediaImageRequest {
        upload_id: "upload_1".to_owned(),
        md5: "e10adc3949ba59abbe56e057f20f883e".to_owned(),
    }))
    .unwrap();
    assert_eq!(completed.url.as_deref(), Some("qqbot-media://image/v1/tok"));

    let listed = block_on(media.list(Some("c0"))).unwrap();
    assert_eq!(listed.total, Some(1));
    assert_eq!(listed.images[0].file_name.as_deref(), Some("kline.png"));

    block_on(media.delete("img_1")).unwrap();

    let reqs = mock.take_recorded();
    assert_eq!(reqs[0].method, Method::POST);
    assert!(reqs[0].uri.ends_with("/v2/users/USR1/stream_messages"));
    assert_eq!(reqs[0].body.as_ref().unwrap()["input_state"], 20);
    assert_eq!(reqs[0].body.as_ref().unwrap()["input_mode"], "append");
    assert_eq!(reqs[0].body.as_ref().unwrap()["content_type"], "markdown");
    assert_eq!(
        reqs[0].body.as_ref().unwrap()["suggest_prompt"][0]["text"],
        "继续展开讲讲"
    );
    assert!(reqs[1].uri.ends_with("/v2/media-images/prepare"));
    assert!(reqs[2].uri.ends_with("/v2/media-images/complete"));
    assert!(reqs[3].uri.ends_with("/v2/media-images?cursor=c0"));
    assert_eq!(reqs[4].method, Method::DELETE);
    assert!(reqs[4].uri.ends_with("/v2/media-images/img%5F1/delete"));
}

#[test]
fn message_models_new_fields_serde() {
    let req = SendMessageRequest {
        content: None,
        msg_type: MessageType::Card,
        markdown: Some(MessageMarkdown {
            content: Some("![img](https://example.com/a.png)".to_owned()),
            custom_template_id: None,
            params: None,
            force_verify_image_resource: Some(true),
            keyboard: None,
        }),
        keyboard: None,
        ark: None,
        media: None,
        embed: None,
        message_reference: None,
        event_id: None,
        msg_id: Some("msg_1".to_owned()),
        msg_seq: Some(1),
        is_wakeup: Some(false),
        card: Some(MessageCard::tuwen(
            "标题",
            "描述",
            "https://example.com",
            "https://example.com/p.png",
        )),
        input_notify: Some(InputNotify {
            input_type: 1,
            input_second: Some(60),
        }),
        suggest_prompt: Some(vec![SuggestPrompt {
            text: "推荐一部电影".to_owned(),
        }]),
    };

    let val = serde_json::to_value(&req).unwrap();
    assert_eq!(val["msg_type"], 8);
    assert_eq!(val["markdown"]["force_verify_image_resource"], true);
    assert_eq!(val["card"]["type"], "tuwen");
    assert_eq!(val["card"]["content"]["title"], "标题");
    assert_eq!(val["input_notify"]["input_type"], 1);
    assert_eq!(val["is_wakeup"], false);
    assert_eq!(val["suggest_prompt"][0]["text"], "推荐一部电影");
    assert_eq!(serde_json::to_value(MessageType::InputNotify).unwrap(), 6);

    let resp: SendMessageResponse = serde_json::from_value(json!({
        "id": "ROBOT1.0_abc",
        "timestamp": "2026-07-21T10:30:00+08:00",
        "ext_info": {
            "ref_idx": "REFIDX_xyz=="
        }
    }))
    .unwrap();
    assert_eq!(
        resp.ext_info.unwrap().ref_idx.as_deref(),
        Some("REFIDX_xyz==")
    );
}
