#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("数据库错误: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("IO错误: {0}")]
    Io(#[from] std::io::Error),
    #[error("网络错误: {0}")]
    Reqwest(#[from] reqwest::Error),
    #[error("JSON错误: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Keychain错误: {0}")]
    Keyring(String),
    #[error("{0}")]
    General(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<keyring_core::Error> for AppError {
    fn from(e: keyring_core::Error) -> Self {
        AppError::Keyring(e.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;

// 辅助：将 JSON TEXT 列解析为 Vec<String>
pub fn parse_json_string_array(text: &str) -> Vec<String> {
    serde_json::from_str(text).unwrap_or_default()
}

// 辅助：将 Vec<String> 编码为 JSON TEXT
pub fn to_json_string_array(arr: &[String]) -> String {
    serde_json::to_string(arr).unwrap_or_else(|_| "[]".to_string())
}

// 辅助：截断字符串用于日志摘要
pub fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max])
    }
}
