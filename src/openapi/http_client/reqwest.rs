use http::header::CONTENT_TYPE;
use http::{Request, Response};
use serde::de::DeserializeOwned;
use serde::Serialize;
use thiserror::Error;

use super::HttpClient;

#[derive(Debug, Error)]
pub enum ReqwestError {
    #[error(transparent)]
    Request(#[from] reqwest::Error),
    #[error("failed to deserialize response body: {source}; raw body: {body}")]
    Deserialize {
        #[source]
        source: serde_json::Error,
        body: String,
    },
}

impl HttpClient for reqwest::Client {
    type Error = ReqwestError;

    async fn send<Req, Resp, Err>(
        &self,
        request: Request<Req>,
    ) -> Result<Response<Result<Resp, Err>>, Self::Error>
    where
        Req: Serialize + Send,
        Resp: DeserializeOwned,
        Err: DeserializeOwned,
    {
        let (parts, body) = request.into_parts();
        let has_content_type = parts.headers.contains_key(CONTENT_TYPE);
        let mut builder = self
            .request(parts.method, parts.uri.to_string())
            .headers(parts.headers);
        match serde_json::to_vec(&body) {
            Ok(bytes) if bytes == b"null" => {}
            Ok(bytes) => {
                if !has_content_type {
                    builder = builder.header(CONTENT_TYPE, "application/json");
                }
                builder = builder.body(bytes);
            }
            Err(_) => {
                builder = builder.json(&body);
            }
        }

        let resp = builder.send().await?;
        let status = resp.status();
        let version = resp.version();
        let headers = resp.headers().clone();
        let bytes = resp.bytes().await?;

        let body = if status.is_success() {
            let slice = if bytes.is_empty() {
                b"null".as_slice()
            } else {
                &bytes
            };
            // 为了后续如果出现序列化 错误的情况能够修正代码，先拿到原始文本再序列化
            let data = serde_json::from_slice::<Resp>(slice).map_err(|source| {
                ReqwestError::Deserialize {
                    source,
                    body: String::from_utf8_lossy(&bytes).into_owned(),
                }
            })?;
            Ok(data)
        } else {
            let err = serde_json::from_slice::<Err>(&bytes).map_err(|source| {
                ReqwestError::Deserialize {
                    source,
                    body: String::from_utf8_lossy(&bytes).into_owned(),
                }
            })?;
            Err(err)
        };

        let mut response = Response::new(body);
        *response.status_mut() = status;
        *response.version_mut() = version;
        *response.headers_mut() = headers;
        Ok(response)
    }
}
