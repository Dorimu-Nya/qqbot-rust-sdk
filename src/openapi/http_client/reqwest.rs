use http::header::CONTENT_TYPE;
use http::{Request, Response, StatusCode};
use serde::de::DeserializeOwned;
use serde::Serialize;

use super::HttpClient;

impl HttpClient for reqwest::Client {
    type Error = reqwest::Error;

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

        let body = if status.is_success() {
            if status == StatusCode::NO_CONTENT || resp.content_length() == Some(0) {
                if let Ok(value) = serde_json::from_slice::<Resp>(b"null") {
                    let mut response = Response::new(Ok(value));
                    *response.status_mut() = status;
                    *response.version_mut() = version;
                    *response.headers_mut() = headers;
                    return Ok(response);
                }
            }
            Ok(resp.json::<Resp>().await?)
        } else {
            Err(resp.json::<Err>().await?)
        };

        let mut response = Response::new(body);
        *response.status_mut() = status;
        *response.version_mut() = version;
        *response.headers_mut() = headers;
        Ok(response)
    }
}
