use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::de::DeserializeOwned;
use serde_json::json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    BadRequest,
    WeakPassword,
    InvalidKey,
    AdminResetForbidden,
    NotLocalUser,
    UnknownPeer,
    NotFound,
    NotPending,
    NameTaken,
    PayloadTooLarge,
    UpstreamUnavailable,
    Internal,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BadRequest => "BAD_REQUEST",
            Self::WeakPassword => "WEAK_PASSWORD",
            Self::InvalidKey => "INVALID_KEY",
            Self::AdminResetForbidden => "ADMIN_RESET_FORBIDDEN",
            Self::NotLocalUser => "NOT_LOCAL_USER",
            Self::UnknownPeer => "UNKNOWN_PEER",
            Self::NotFound => "NOT_FOUND",
            Self::NotPending => "NOT_PENDING",
            Self::NameTaken => "NAME_TAKEN",
            Self::PayloadTooLarge => "PAYLOAD_TOO_LARGE",
            Self::UpstreamUnavailable => "UPSTREAM_UNAVAILABLE",
            Self::Internal => "INTERNAL",
        }
    }

    pub fn status(self) -> StatusCode {
        match self {
            Self::BadRequest | Self::WeakPassword => StatusCode::BAD_REQUEST,
            Self::InvalidKey => StatusCode::UNAUTHORIZED,
            Self::AdminResetForbidden | Self::NotLocalUser | Self::UnknownPeer => StatusCode::FORBIDDEN,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::NotPending | Self::NameTaken => StatusCode::CONFLICT,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::UpstreamUnavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
}

impl ApiError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::BadRequest, message)
    }

    pub fn upstream() -> Self {
        Self::new(ErrorCode::UpstreamUnavailable, "Máy chủ NetBird tạm thời không phản hồi")
    }

    pub fn busy() -> Self {
        Self::new(ErrorCode::UpstreamUnavailable, "Hệ thống đang bận, vui lòng thử lại")
    }

    pub fn internal() -> Self {
        Self::new(ErrorCode::Internal, "Lỗi nội bộ")
    }

    pub fn unknown_peer() -> Self {
        Self::new(ErrorCode::UnknownPeer, "Máy này không thuộc mạng Polym")
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::NotFound, message)
    }

    pub fn invalid_key() -> Self {
        Self::new(ErrorCode::InvalidKey, "Recovery key không hợp lệ")
    }

    pub fn admin_forbidden() -> Self {
        Self::new(ErrorCode::AdminResetForbidden, "Tài khoản quản trị không được đặt lại mật khẩu ở đây")
    }

    pub fn not_local() -> Self {
        Self::new(ErrorCode::NotLocalUser, "Chỉ tài khoản mật khẩu (local) mới dùng được chức năng này")
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        tracing::error!(error = %e, "database error");
        Self::internal()
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({ "error": { "code": self.code.as_str(), "message": self.message } });
        (self.code.status(), Json(body)).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match Json::<T>::from_request(req, state).await {
            Ok(Json(v)) => Ok(Self(v)),
            Err(rej) => Err(map_rejection(rej)),
        }
    }
}

fn map_rejection(rej: JsonRejection) -> ApiError {
    if rej.status() == StatusCode::PAYLOAD_TOO_LARGE {
        ApiError::new(ErrorCode::PayloadTooLarge, "Yêu cầu quá lớn")
    } else {
        ApiError::bad_request("Dữ liệu gửi lên không hợp lệ")
    }
}
