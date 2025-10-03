use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Open123Response<T> {
    pub code: i32,
    pub message: String,
    pub data: Option<T>,

    #[serde(rename = "x-traceID")]
    pub trace_id: String,
}

#[derive(Debug, Serialize)]
pub struct AccessTokenRequest {
    #[serde(rename = "clientID")]
    pub client_id: String,
    #[serde(rename = "clientSecret")]
    pub client_secret: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccessTokenResponse {
    pub access_token: String,
    pub expired_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileListResponse {
    /// -1代表最后一页（无需再翻页查询）其他代表下一页开始的文件id，携带到请求参数中
    pub last_file_id: i32,
    pub file_list: Vec<FileListItemResponse>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileListItemResponse {
    pub file_id: i32,
    pub filename: String,
    /// 0-文件  1-文件夹
    #[serde(rename = "type")]
    pub typ: u8,
    pub size: u64,
    /// md5
    pub etag: String,
    /// 文件审核状态。大于 100 为审核驳回文件
    _status: i32,
    _parent_file_id: i32,
    /// 文件分类：0-未知 1-音频 2-视频 3-图片
    _category: u8,
    /// 该文件是否在回收站  0否、1是
    pub trashed: u8,
    _create_at: String,
    pub update_at: String,
}
