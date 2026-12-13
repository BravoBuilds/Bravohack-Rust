use chrono::{DateTime, Utc};
use directories::ProjectDirs;
use serde::Deserialize;
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, time::Duration};
use uuid::Uuid;

pub const API: &str = "https://bravohack.tmneijsel.workers.dev";

pub fn data_dir() -> Result<PathBuf, String> {
    let path = ProjectDirs::from("com", "BravoBuilds", "BravoHack-Rust")
        .ok_or("No local application data directory is available.")?
        .data_local_dir().to_path_buf();
    fs::create_dir_all(&path).map_err(|_| "Cannot create local data directory.")?;
    Ok(path)
}

fn private_options() -> fs::OpenOptions {
    let mut options = fs::OpenOptions::new();
    options.write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

fn read_id(path: &Path) -> Result<String, String> {
    let raw = fs::read_to_string(path).map_err(|_| "Cannot read installation ID.")?;
    Uuid::parse_str(raw.trim())
        .map(|id| id.hyphenated().to_string())
        .map_err(|_| "Installation ID is invalid. Restore your original installation.id.")
}

fn installation_id(dir: &Path) -> Result<String, String> {
    let path = dir.join("installation.id");
    if path.exists() {
        return read_id(&path);
    }
    let id = Uuid::new_v4().hyphenated().to_string();
    match private_options().create_new(true).open(&path) {
        Ok(mut file) => {
            file.write_all(id.as_bytes()).and_then(|_| file.sync_all())
                .map_err(|_| "Cannot save installation ID.")?;
            Ok(id)
        }
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => read_id(&path),
        Err(_) => Err("Cannot create installation ID.".into()),
    }
}

pub fn read_remembered(dir: &Path) -> Option<String> {
    let key = fs::read_to_string(dir.join("remembered.key")).ok()?;
    let key = key.trim();
    if key.is_empty() || key.len() > 512 { None } else { Some(key.to_owned()) }
}

pub fn remember(dir: &Path, key: Option<&str>) -> Result<(), String> {
    let path = dir.join("remembered.key");
    if let Some(key) = key {
        let mut file = private_options().create(true).truncate(true).open(&path)
            .map_err(|_| "Cannot save remembered key.")?;
        file.write_all(key.as_bytes()).map_err(|_| "Cannot save remembered key.".into())
    } else {
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err("Cannot remove remembered key.".into()),
        }
    }
}

#[derive(Debug)]
pub struct License {
    pub expires_at: Option<DateTime<Utc>>,
}

impl License {
    pub fn expired(&self) -> bool {
        self.expires_at.as_ref().is_some_and(|date| date <= &Utc::now())
    }
    pub fn description(&self) -> String {
        match &self.expires_at {
            None => "Permanent license".into(),
            Some(date) => {
                let seconds = (*date - Utc::now()).num_seconds().max(0);
                format!("License: {}d {:02}h {:02}m remaining", seconds / 86400, seconds / 3600 % 24, seconds / 60 % 60)
            }
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiResponse {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    binding_type: Option<String>,
    #[serde(default)]
    permanent: bool,
    #[serde(default)]
    expires_at: Option<String>,
}

fn validate(status: u16, reply: ApiResponse) -> Result<License, String> {
    if status != 200 || !reply.ok {
        return Err(match reply.error.as_deref() {
            Some("INVALID_KEY") => "Invalid license key.",
            Some("KEY_ALREADY_USED") => "This key is bound to another installation or legacy account.",
            Some("KEY_EXPIRED") => "This license has expired.",
            Some("KEY_REVOKED") => "This license has been revoked.",
            Some("DEVICE_ID_REQUIRED" | "INVALID_DEVICE_ID") => "Installation ID rejected. Check local storage.",
            Some("INVALID_USER_ID") => "The license server needs the installation-binding Worker update.",
            _ => "License verification failed. Please try again.",
        }.into());
    }
    if reply.binding_type.as_deref() != Some("installation") {
        return Err("The server did not confirm an installation-bound license.".into());
    }
    let expires_at = match reply.expires_at {
        Some(value) => Some(DateTime::parse_from_rfc3339(&value)
            .map_err(|_| "Invalid license expiry received.")?.with_timezone(&Utc)),
        None if reply.permanent => None,
        None => return Err("License expiry is missing.".into()),
    };
    let license = License { expires_at };
    if license.expired() {
        return Err("This license has expired.".into());
    }
    Ok(license)
}

pub fn verify(dir: &Path, key: &str) -> Result<License, String> {
    let key = key.trim();
    if key.is_empty() || key.len() > 512 {
        return Err("Enter a valid license key.".into());
    }
    let id = installation_id(dir)?;
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(12))
        .redirect(reqwest::redirect::Policy::none())
        .build().map_err(|_| "Cannot initialize HTTPS client.")?;
    let response = client.post(API)
        .json(&serde_json::json!({"key": key, "deviceId": id}))
        .send().map_err(|_| "Could not reach the license server.")?;
    let status = response.status().as_u16();
    let reply: ApiResponse = response.json().map_err(|_| "Invalid license server response.")?;
    validate(status, reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parse(value: &str) -> ApiResponse { serde_json::from_str(value).unwrap() }
    #[test]
    fn permanent_installation_allowed() {
        assert!(validate(200, parse(r#"{"ok":true,"bindingType":"installation","permanent":true}"#)).is_ok());
    }
    #[test]
    fn legacy_account_rejected() {
        assert!(validate(200, parse(r#"{"ok":true,"bindingType":"account","permanent":true}"#)).is_err());
    }
    #[test]
    fn expired_or_missing_expiry_rejected() {
        assert!(validate(200, parse(r#"{"ok":true,"bindingType":"installation","expiresAt":"2000-01-01T00:00:00Z"}"#)).is_err());
        assert!(validate(200, parse(r#"{"ok":true,"bindingType":"installation"}"#)).is_err());
    }
    #[test]
    fn server_rejection_never_unlocks() {
        assert!(validate(409, parse(r#"{"ok":false,"error":"KEY_ALREADY_USED"}"#)).is_err());
        assert!(validate(500, parse(r#"{"ok":true,"bindingType":"installation","permanent":true}"#)).is_err());
    }
}
