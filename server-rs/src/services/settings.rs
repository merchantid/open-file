//! Pengaturan: satu berkas JSON, dibaca utuh, ditulis utuh.
use crate::error::Result;
use crate::models::Settings;
use serde_json::Value;

/// Tambal sebagian. Medan yang tidak disebut tetap seperti semula — UI mengirim satu medan
/// saat Anda mengubah satu sakelar, bukan seluruh isinya.
pub fn patch(current: &Settings, patch: &Value) -> Result<Settings> {
	let mut base = serde_json::to_value(current)?;
	let (Value::Object(base_map), Value::Object(patch_map)) = (&mut base, patch) else {
		return Err(crate::error::AppError::bad("Tambalan pengaturan harus objek"));
	};
	for (k, v) in patch_map {
		// Kunci yang tidak dikenal diabaikan, bukan disimpan: berkas pengaturan tidak
		// boleh jadi tempat penampungan sampah dari UI versi lain.
		if base_map.contains_key(k) {
			base_map.insert(k.clone(), v.clone());
		}
	}
	Ok(serde_json::from_value(base)?)
}

#[cfg(test)]
mod tests {
	use super::*;
	use serde_json::json;

	#[test]
	fn menambal_satu_medan_saja() {
		let awal = Settings::default();
		let hasil = patch(&awal, &json!({ "theme": "dark" })).unwrap();
		assert_eq!(hasil.theme, "dark");
		assert_eq!(hasil.font_size, awal.font_size, "yang lain tidak ikut berubah");
	}

	#[test]
	fn kunci_asing_diabaikan() {
		let hasil = patch(&Settings::default(), &json!({ "entahApa": 1, "wordWrap": false })).unwrap();
		assert!(!hasil.word_wrap);
	}

	#[test]
	fn tipe_salah_ditolak() {
		assert!(patch(&Settings::default(), &json!({ "fontSize": "besar" })).is_err());
		assert!(patch(&Settings::default(), &json!("bukan objek")).is_err());
	}
}
