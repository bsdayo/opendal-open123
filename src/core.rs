use crate::builder::Open123Config;
use crate::models::{
    AccessTokenRequest, AccessTokenResponse, FileListItemResponse, FileListResponse,
    Open123Response,
};
use bytes::Buf;
use chrono::{Duration, Utc};
use http::{HeaderName, HeaderValue, Request, header};
use opendal::raw::{
    AccessorInfo, format_authorization_by_bearer, new_json_deserialize_error,
    new_json_serialize_error, new_request_build_error,
};
use opendal::{Buffer, Error, ErrorKind};
use serde::de::DeserializeOwned;
use std::sync::Arc;
use tokio::sync::Mutex;

const API_ENDPOINT: &str = "https://open-api.123pan.com";

#[derive(Debug, Clone, Default)]
pub struct Open123State {
    pub access_token: Arc<Mutex<Option<AccessTokenResponse>>>,
}

#[derive(Clone, Debug)]
pub struct Open123Core {
    pub config: Open123Config,
    pub state: Open123State,
    pub info: Arc<AccessorInfo>,
}

impl Open123Core {
    /// 发送 API 请求
    ///
    /// https://123yunpan.yuque.com/org-wiki-123yunpan-muaork/cr6ced/txgcvbfgh0gtuad5#
    pub async fn send_api<T>(
        &self,
        mut req: Request<Buffer>,
        token: Option<&str>,
    ) -> opendal::Result<T>
    where
        T: DeserializeOwned,
    {
        // req.headers_mut().insert(
        //     header::USER_AGENT,
        //     HeaderValue::from_str(&format!("opendal/{VERSION}")).unwrap(),
        // );
        req.headers_mut().insert(
            HeaderName::from_static("platform"),
            HeaderValue::from_str("open_platform").unwrap(),
        );
        req.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_str("application/json").unwrap(),
        );
        if let Some(token) = token {
            req.headers_mut().insert(
                header::AUTHORIZATION,
                HeaderValue::from_str(&format_authorization_by_bearer(token)?).unwrap(),
            );
        }

        let res = self.info.http_client().send(req).await?;
        if !res.status().is_success() {
            return Err(Error::new(
                ErrorKind::Unexpected,
                format!("request failed with status: {}", res.status()),
            ));
        }

        let res: Open123Response<T> = serde_json::from_reader(res.into_body().reader())
            .map_err(new_json_deserialize_error)?;

        match res {
            Open123Response {
                code: 0,
                data: Some(data),
                ..
            } => Ok(data),
            Open123Response { code: 429, .. } => Err(Error::new(
                ErrorKind::RateLimited,
                format!("request too frequent ({})", res.trace_id),
            )),
            _ => Err(Error::new(
                ErrorKind::Unexpected,
                format!("{} ({})", res.message, res.trace_id),
            )),
        }
    }

    pub async fn get_or_refresh_access_token(&self) -> opendal::Result<String> {
        let mut token_guard = self.state.access_token.lock().await;
        if let Some(token) = &*token_guard {
            // 颁发后的 Token 有效期为 30 天
            if token.expired_at > Utc::now() - Duration::hours(1) {
                return Ok(token.access_token.clone());
            }
        }

        // 旧 access_token 不存在或即将过期，重新获取
        let body = AccessTokenRequest {
            client_id: self.config.client_id.clone().unwrap(),
            client_secret: self.config.client_secret.clone().unwrap(),
        };
        let body = serde_json::to_vec(&body).map_err(new_json_serialize_error)?;
        let body = Buffer::from(body);

        let req = Request::post(format!("{API_ENDPOINT}/api/v1/access_token"))
            .body(body)
            .map_err(new_request_build_error)?;

        let res = self.send_api::<AccessTokenResponse>(req, None).await?;
        let token = res.access_token.clone();
        *token_guard = Some(res);

        Ok(token)
    }

    pub async fn get_file_by_path(
        &self,
        path: &str,
        token: &str,
    ) -> opendal::Result<FileListItemResponse> {
        let path = path.trim_end_matches('/');
        let parts = path.split('/').collect::<Vec<_>>();

        // 每次从根目录开始查找
        let mut parent_file = None::<FileListItemResponse>;

        for part in parts {
            let mut last_file_id = None::<i32>;
            let mut found = false;

            // -1 代表最后一页（无需再翻页查询）
            while last_file_id != Some(-1) && !found {
                let parent_id = if let Some(parent) = &parent_file {
                    parent.file_id
                } else {
                    0 // 根目录的 parent_id 为 0
                };

                let req = Request::get(format!(
                    "{API_ENDPOINT}/api/v2/file/list?parentFileId={parent_id}&limit=100{}",
                    if let Some(last_file_id) = last_file_id {
                        format!("&lastFileId={last_file_id}")
                    } else {
                        "".to_string()
                    }
                ))
                .body(Buffer::new())
                .map_err(new_request_build_error)?;
                let res = self.send_api::<FileListResponse>(req, Some(token)).await?;

                last_file_id = Some(res.last_file_id);
                for item in res.file_list {
                    // 忽略回收站中的文件
                    if item.trashed == 1 {
                        continue;
                    }
                    if item.filename == part {
                        parent_file = Some(item);
                        found = true;
                        break;
                    }
                }
            }

            // 没有下一页了，且还没找到，说明路径不存在
            if !found {
                return Err(Error::new(ErrorKind::NotFound, "no such file or directory"));
            }
        }

        // 若找到，parent_file 即为最后一级目录或文件
        Ok(parent_file.unwrap())
    }
}
