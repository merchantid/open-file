//! Satu tipe galat untuk seluruh RPC. Pesannya ikut dikirim ke UI apa adanya, jadi tulis
//! kalimat yang pantas dibaca orang, bukan jejak internal.
use axum::http::StatusCode;
use std::fmt;

#[derive(Debug)]
pub enum AppError {
	/// Permintaan salah bentuk: parameter kurang, nama tidak sah.
	BadRequest(String),
	/// Path di luar folder yang sudah ditambahkan, atau token tidak cocok.
	Forbidden(String),
	NotFound(String),
	Internal(String),
}

impl AppError {
	pub fn status(&self) -> StatusCode {
		match self {
			Self::BadRequest(_) => StatusCode::BAD_REQUEST,
			Self::Forbidden(_) => StatusCode::FORBIDDEN,
			Self::NotFound(_) => StatusCode::NOT_FOUND,
			Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
		}
	}

	pub fn bad(m: impl Into<String>) -> Self {
		Self::BadRequest(m.into())
	}
	pub fn forbidden(m: impl Into<String>) -> Self {
		Self::Forbidden(m.into())
	}
	pub fn not_found(m: impl Into<String>) -> Self {
		Self::NotFound(m.into())
	}
	pub fn internal(m: impl Into<String>) -> Self {
		Self::Internal(m.into())
	}
}

impl fmt::Display for AppError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let m = match self {
			Self::BadRequest(m) | Self::Forbidden(m) | Self::NotFound(m) | Self::Internal(m) => m,
		};
		f.write_str(m)
	}
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
	fn from(e: std::io::Error) -> Self {
		use std::io::ErrorKind::*;
		match e.kind() {
			NotFound => Self::NotFound(e.to_string()),
			PermissionDenied => Self::Forbidden(e.to_string()),
			_ => Self::Internal(e.to_string()),
		}
	}
}

impl From<serde_json::Error> for AppError {
	fn from(e: serde_json::Error) -> Self {
		Self::BadRequest(e.to_string())
	}
}

pub type Result<T> = std::result::Result<T, AppError>;
