use std::collections::BTreeMap;

use crate::error::ApiError;

pub const USERNAME_MIN: usize = 3;
pub const USERNAME_MAX: usize = 64;
pub const NAME_MAX: usize = 120;
pub const PASSWORD_MIN: usize = 8;
pub const PASSWORD_MAX: usize = 128;
pub const TITLE_MAX: usize = 160;
pub const DESCRIPTION_MAX: usize = 4000;
pub const MESSAGE_MAX: usize = 2000;
pub const REASON_MAX: usize = 1000;
pub const CATALOG_NAME_MAX: usize = 100;
pub const FAQ_TITLE_MAX: usize = 180;
pub const FAQ_CONTENT_MAX: usize = 6000;

pub fn normalize_username(raw: &str) -> Result<String, String> {
    let val = raw.trim().to_lowercase();
    if val.len() < USERNAME_MIN || val.len() > USERNAME_MAX {
        return Err(format!(
            "Username harus terdiri dari {USERNAME_MIN}-{USERNAME_MAX} karakter."
        ));
    }
    if !val
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err("Username hanya boleh berisi huruf kecil, angka, titik, garis bawah, atau tanda hubung.".to_string());
    }
    Ok(val)
}

pub fn validate_password(raw: &str) -> Result<(), String> {
    if raw.chars().count() < PASSWORD_MIN {
        return Err(format!("Password minimal {PASSWORD_MIN} karakter."));
    }
    if raw.chars().count() > PASSWORD_MAX {
        return Err(format!("Password maksimal {PASSWORD_MAX} karakter."));
    }
    Ok(())
}

pub fn validate_text(
    field_label: &str,
    raw: &str,
    min_chars: usize,
    max_chars: usize,
) -> Result<String, String> {
    let trimmed = raw.trim();
    let len = trimmed.chars().count();
    if len < min_chars {
        return Err(format!(
            "{field_label} wajib diisi (minimal {min_chars} karakter)."
        ));
    }
    if len > max_chars {
        return Err(format!("{field_label} maksimal {max_chars} karakter."));
    }
    Ok(trimmed.to_string())
}

pub fn validate_optional_text(
    field_label: &str,
    raw: Option<&str>,
    max_chars: usize,
) -> Result<Option<String>, String> {
    let Some(r) = raw else {
        return Ok(None);
    };
    let trimmed = r.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max_chars {
        return Err(format!("{field_label} maksimal {max_chars} karakter."));
    }
    Ok(Some(trimmed.to_string()))
}

pub fn validate_report_fields(
    title: &str,
    description: &str,
) -> Result<(String, String), ApiError> {
    let mut fields = BTreeMap::new();
    let t = match validate_text("Judul laporan", title, 5, TITLE_MAX) {
        Ok(v) => v,
        Err(e) => {
            fields.insert("title".to_string(), e);
            String::new()
        }
    };
    let d = match validate_text("Deskripsi laporan", description, 10, DESCRIPTION_MAX) {
        Ok(v) => v,
        Err(e) => {
            fields.insert("description".to_string(), e);
            String::new()
        }
    };
    if !fields.is_empty() {
        return Err(ApiError::validation(
            "Periksa kembali data laporan.",
            fields,
        ));
    }
    Ok((t, d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn username_validation() {
        assert_eq!(normalize_username("  Budi.123 ").unwrap(), "budi.123");
        assert!(normalize_username("ab").is_err());
        assert!(normalize_username("budi spasi").is_err());
        assert!(normalize_username("budi<script>").is_err());
    }

    #[test]
    fn password_validation() {
        assert!(validate_password("1234567").is_err());
        assert!(validate_password("12345678").is_ok());
    }
}
