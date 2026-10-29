//! Non-sensitive engineering request/activation receipts, never account data.
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivationReceipt {
    pub schema: u32,
    pub request_id: String,
    pub sender_pid: u32,
    pub receiver_pid: u32,
    pub received_at_ms: u64,
}

pub struct ReceiptStore {
    root: PathBuf,
}
#[derive(Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Issued {
    schema: u32,
    request_id: String,
    sender_pid: u32,
}

fn valid_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl ReceiptStore {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
        }
    }
    fn read<T: serde::de::DeserializeOwned>(&self, path: &Path) -> Result<T, String> {
        if path
            .symlink_metadata()
            .map_err(|_| "工程通知记录不存在。")?
            .file_type()
            .is_symlink()
        {
            return Err("工程通知记录被链接占用。".into());
        }
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .map_err(|_| "无法读取工程通知记录。")?
            .take(4097)
            .read_to_end(&mut bytes)
            .map_err(|_| "读取工程通知记录失败。")?;
        if bytes.len() > 4096 {
            return Err("工程通知记录超限。".into());
        }
        serde_json::from_slice(&bytes).map_err(|_| "工程通知记录损坏。".into())
    }
    fn publish<T: Serialize>(&self, path: &Path, value: &T) -> Result<bool, String> {
        let bytes = serde_json::to_vec(value).map_err(|_| "工程通知记录编码失败。")?;
        let mut staged =
            tempfile::NamedTempFile::new_in(&self.root).map_err(|_| "无法准备工程通知记录。")?;
        staged
            .write_all(&bytes)
            .and_then(|()| staged.as_file().sync_all())
            .map_err(|_| "工程通知记录保存失败。")?;
        match staged.persist_noclobber(path) {
            Ok(_) => Ok(true),
            Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
            Err(_) => Err("工程通知记录发布失败，原记录保留。".into()),
        }
    }
    pub fn issue(&self, request: &str, sender_pid: u32) -> Result<(), String> {
        if !valid_id(request) || sender_pid == 0 {
            return Err("工程通知请求标识无效。".into());
        }
        std::fs::create_dir_all(&self.root).map_err(|_| "无法准备工程通知目录。")?;
        if self
            .root
            .symlink_metadata()
            .map_err(|_| "无法核对工程通知目录。")?
            .file_type()
            .is_symlink()
        {
            return Err("工程通知目录被链接占用。".into());
        }
        let value = Issued {
            schema: 1,
            request_id: request.into(),
            sender_pid,
        };
        let path = self.root.join(format!("issued-{request}.json"));
        if !self.publish(&path, &value)? && self.read::<Issued>(&path)? != value {
            return Err("工程通知请求已有其他记录，未覆盖。".into());
        }
        Ok(())
    }
    pub fn accept(
        &self,
        app_id: &str,
        arguments: &str,
        receiver_pid: u32,
        now_ms: u64,
    ) -> Result<ActivationReceipt, String> {
        let request = arguments
            .strip_prefix("v00-notification:")
            .filter(|s| valid_id(s))
            .ok_or("未知工程通知激活参数。")?;
        if app_id != crate::notification_identity::APP_ID || receiver_pid == 0 || now_ms == 0 {
            return Err("通知激活来源或接收状态无效。".into());
        }
        let issued: Issued = self.read(&self.root.join(format!("issued-{request}.json")))?;
        if issued.schema != 1 || issued.request_id != request || issued.sender_pid == 0 {
            return Err("通知请求记录与激活标识不一致。".into());
        }
        let path = self.root.join(format!("accepted-{request}.json"));
        let proposed = ActivationReceipt {
            schema: 1,
            request_id: request.into(),
            sender_pid: issued.sender_pid,
            receiver_pid,
            received_at_ms: now_ms,
        };
        // Publication is exclusive: concurrent/repeated callbacks keep the first receipt.
        self.publish(&path, &proposed)?;
        let accepted: ActivationReceipt = self.read(&path)?;
        if accepted.schema != 1
            || accepted.request_id != request
            || accepted.sender_pid != issued.sender_pid
            || accepted.receiver_pid == 0
            || accepted.received_at_ms == 0
        {
            return Err("通知激活回执校验失败，原记录保留。".into());
        }
        Ok(accepted)
    }

    /// Returns the most recent valid receipt published by this application's activator.
    /// Missing state is normal before the first notification activation; suspicious state is not ignored.
    pub fn latest_accepted(&self) -> Result<Option<ActivationReceipt>, String> {
        let root = match self.root.symlink_metadata() {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err("无法核对工程通知目录。".into()),
        };
        if root.file_type().is_symlink() {
            return Err("工程通知目录被链接占用。".into());
        }
        if !root.is_dir() {
            return Err("工程通知目录类型无效。".into());
        }

        let mut latest = None;
        for entry in std::fs::read_dir(&self.root).map_err(|_| "无法读取工程通知目录。")?
        {
            let entry = entry.map_err(|_| "无法读取工程通知目录。")?;
            let file_name = entry.file_name();
            let Some(file_name) = file_name.to_str() else {
                continue;
            };
            let Some(request_id) = file_name
                .strip_prefix("accepted-")
                .and_then(|value| value.strip_suffix(".json"))
                .filter(|value| valid_id(value))
            else {
                continue;
            };
            let path = entry.path();
            let metadata = path
                .symlink_metadata()
                .map_err(|_| "无法核对工程通知记录。")?;
            if metadata.file_type().is_symlink() {
                return Err("工程通知记录被链接占用。".into());
            }
            if !metadata.is_file() {
                return Err("工程通知记录类型无效。".into());
            }
            let receipt: ActivationReceipt = self.read(&path)?;
            if receipt.schema != 1
                || receipt.request_id != request_id
                || receipt.sender_pid == 0
                || receipt.receiver_pid == 0
                || receipt.received_at_ms == 0
            {
                return Err("通知激活回执校验失败，原记录保留。".into());
            }
            if latest.as_ref().is_none_or(|current: &ActivationReceipt| {
                (receipt.received_at_ms, &receipt.request_id)
                    > (current.received_at_ms, &current.request_id)
            }) {
                latest = Some(receipt);
            }
        }
        Ok(latest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notification_identity::APP_ID;
    const REQUEST: &str = "0123456789abcdef0123456789abcdef";

    #[test]
    fn issued_request_survives_reopen_and_activation_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        ReceiptStore::new(dir.path()).issue(REQUEST, 123).unwrap();
        let reopened = ReceiptStore::new(dir.path());
        let expected = ActivationReceipt {
            schema: 1,
            request_id: REQUEST.into(),
            sender_pid: 123,
            receiver_pid: 456,
            received_at_ms: 1000,
        };
        let args = format!("v00-notification:{REQUEST}");
        assert_eq!(reopened.accept(APP_ID, &args, 456, 1000).unwrap(), expected);
        assert_eq!(
            ReceiptStore::new(dir.path())
                .accept(APP_ID, &args, 789, 2000)
                .unwrap(),
            expected
        );
    }
    #[test]
    fn accepted_receipt_can_be_read_after_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let store = ReceiptStore::new(dir.path());
        store.issue(REQUEST, 123).unwrap();
        let expected = store
            .accept(APP_ID, &format!("v00-notification:{REQUEST}"), 456, 1000)
            .unwrap();

        assert_eq!(
            ReceiptStore::new(dir.path()).latest_accepted().unwrap(),
            Some(expected)
        );
    }
    #[test]
    fn foreign_unknown_and_malformed_requests_do_not_create_receipts() {
        let dir = tempfile::tempdir().unwrap();
        let store = ReceiptStore::new(dir.path());
        store.issue(REQUEST, 123).unwrap();
        for (app, args) in [
            ("other.app", format!("v00-notification:{REQUEST}")),
            (
                APP_ID,
                "v00-notification:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            ),
            (APP_ID, "v00-notification:../../outside".into()),
            (APP_ID, format!("v00-notification:{REQUEST} --command")),
        ] {
            assert!(store.accept(app, &args, 456, 1000).is_err());
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
    #[test]
    fn damaged_receipt_is_rejected_and_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let store = ReceiptStore::new(dir.path());
        store.issue(REQUEST, 123).unwrap();
        let path = dir.path().join(format!("accepted-{REQUEST}.json"));
        std::fs::write(&path, b"damaged-receipt").unwrap();
        assert!(
            store
                .accept(APP_ID, &format!("v00-notification:{REQUEST}"), 456, 1000)
                .is_err()
        );
        assert_eq!(std::fs::read(path).unwrap(), b"damaged-receipt");
    }
    #[test]
    fn damaged_accepted_receipt_is_not_silently_ignored_after_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(format!("accepted-{REQUEST}.json"));
        std::fs::write(path, b"damaged-receipt").unwrap();

        assert!(ReceiptStore::new(dir.path()).latest_accepted().is_err());
    }
}
