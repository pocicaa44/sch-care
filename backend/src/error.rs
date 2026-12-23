use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use std::collections::BTreeMap;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<BTreeMap<String, String>>,
}

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("{message}")]
    BadRequest { code: &'static str, message: String },

    #[error("{message}")]
    Unauthorized { code: &'static str, message: String },

    #[error("{message}")]
    Forbidden { code: &'static str, message: String },

    #[error("{message}")]
    NotFound { message: String },

    #[error("{message}")]
    Conflict { code: &'static str, message: String },

    #[error("{message}")]
    TooManyRequests {
        message: String,
        retry_after_secs: u64,
    },

    #[error("{message}")]
    Unprocessable {
        code: &'static str,
        message: String,
        fields: Option<BTreeMap<String, String>>,
    },

    #[error("Terjadi kesalahan pada server.")]
    Internal(#[source] anyhow::Error),
}

impl ApiError {
    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::BadRequest {
            code,
            message: message.into(),
        }
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::Unauthorized {
            code: "UNAUTHORIZED",
            message: message.into(),
        }
    }

    pub fn forbidden(code: &'static str, message: impl Into<String>) -> Self {
        Self::Forbidden {
            code,
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound {
            message: message.into(),
        }
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::Conflict {
            code,
            message: message.into(),
        }
    }

    pub fn validation(message: impl Into<String>, fields: BTreeMap<String, String>) -> Self {
        Self::Unprocessable {
            code: "VALIDATION_ERROR",
            message: message.into(),
            fields: if fields.is_empty() {
                None
            } else {
                Some(fields)
            },
        }
    }

    pub fn unprocessable(code: &'static str, message: impl Into<String>) -> Self {
        Self::Unprocessable {
            code,
            message: message.into(),
            fields: None,
        }
    }

    pub fn internal(err: impl Into<anyhow::Error>) -> Self {
        Self::Internal(err.into())
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::RowNotFound => Self::not_found("Data tidak ditemukan."),
            sqlx::Error::Database(db_err) => match db_err.code().as_deref() {
                Some("23505") => {
                    Self::conflict("DUPLICATE_ENTRY", "Data tersebut sudah terdaftar.")
                }
                Some("23503") => Self::conflict(
                    "REFERENCE_IN_USE",
                    "Data masih digunakan oleh catatan lain sehingga tidak dapat dihapus.",
                ),
                Some("23514") => {
                    Self::unprocessable("CONSTRAINT_VIOLATION", "Input melanggar aturan data.")
                }
                _ => {
                    tracing::error!(error = %err, "database error");
                    Self::Internal(anyhow::anyhow!(err))
                }
            },
            _ => {
                tracing::error!(error = %err, "database error");
                Self::Internal(anyhow::anyhow!(err))
            }
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            ApiError::BadRequest { code, message } => (
                StatusCode::BAD_REQUEST,
                Json(ErrorBody {
                    code: code.to_string(),
                    message,
                    fields: None,
                }),
            )
                .into_response(),
            ApiError::Unauthorized { code, message } => (
                StatusCode::UNAUTHORIZED,
                Json(ErrorBody {
                    code: code.to_string(),
                    message,
                    fields: None,
                }),
            )
                .into_response(),
            ApiError::Forbidden { code, message } => (
                StatusCode::FORBIDDEN,
                Json(ErrorBody {
                    code: code.to_string(),
                    message,
                    fields: None,
                }),
            )
                .into_response(),
            ApiError::NotFound { message } => (
                StatusCode::NOT_FOUND,
                Json(ErrorBody {
                    code: "NOT_FOUND".to_string(),
                    message,
                    fields: None,
                }),
            )
                .into_response(),
            ApiError::Conflict { code, message } => (
                StatusCode::CONFLICT,
                Json(ErrorBody {
                    code: code.to_string(),
                    message,
                    fields: None,
                }),
            )
                .into_response(),
            ApiError::TooManyRequests {
                message,
                retry_after_secs,
            } => {
                let mut res = (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(ErrorBody {
                        code: "TOO_MANY_REQUESTS".to_string(),
                        message,
                        fields: None,
                    }),
                )
                    .into_response();
                if let Ok(val) = retry_after_secs.to_string().parse() {
                    res.headers_mut().insert("retry-after", val);
                }
                res
            }
            ApiError::Unprocessable {
                code,
                message,
                fields,
            } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(ErrorBody {
                    code: code.to_string(),
                    message,
                    fields,
                }),
            )
                .into_response(),
            ApiError::Internal(err) => {
                tracing::error!(error = %err, "internal server error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(ErrorBody {
                        code: "INTERNAL_ERROR".to_string(),
                        message: "Terjadi kesalahan internal. Silakan coba kembali.".to_string(),
                        fields: None,
                    }),
                )
                    .into_response()
            }
        }
    }
}

pub type ApiResult<T> = Result<T, ApiError>;
