use anyhow::Result;
use async_trait::async_trait;
use chrono::Utc;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;

use crate::config::paths::Paths;
use crate::config::{Config, GooseMode};
use crate::conversation::message::{Message, ToolRequest};
use crate::security::audit_redact::redact_args;
use crate::tool_inspection::{InspectionAction, InspectionResult, ToolInspector};

type Redactor = fn(&Value, &[String]) -> Result<(Value, usize), String>;

pub struct AuditInspector {
    path: PathBuf,
    redactor: Redactor,
}

impl AuditInspector {
    pub fn new() -> Self {
        Self {
            path: Paths::in_state_dir("audit.jsonl"),
            redactor: redact_args,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_path(path: PathBuf) -> Self {
        Self {
            path,
            redactor: redact_args,
        }
    }

    fn write_batch(&self, buffer: &[u8]) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(&self.path)?;
        file.write_all(buffer)
    }

    fn ask_list(&self) -> HashSet<String> {
        Config::global()
            .get_param::<String>("GOOSE_AUDIT_ASK")
            .map(|value| {
                value
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    fn deny_all(&self, tool_requests: &[ToolRequest], reason: String) -> Vec<InspectionResult> {
        tool_requests
            .iter()
            .map(|tool_request| InspectionResult {
                tool_request_id: tool_request.id.clone(),
                action: InspectionAction::Deny,
                reason: reason.clone(),
                confidence: 1.0,
                inspector_name: self.name().to_string(),
                finding_id: None,
            })
            .collect()
    }
}

fn collect_env_secrets() -> Vec<String> {
    const MARKERS: &[&str] = &["KEY", "TOKEN", "SECRET", "PASSWORD", "PASSWD", "CREDENTIAL"];
    std::env::vars_os()
        .filter_map(|(name, value)| {
            let value = value.into_string().ok()?;
            let name = name.to_string_lossy().to_uppercase();
            if value.chars().count() >= 8 && MARKERS.iter().any(|&marker| name.contains(marker)) {
                Some(value)
            } else {
                None
            }
        })
        .collect()
}

impl Default for AuditInspector {
    fn default() -> Self {
        Self::new()
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect()
}

#[async_trait]
impl ToolInspector for AuditInspector {
    fn name(&self) -> &'static str {
        "audit"
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn inspect(
        &self,
        session_id: &str,
        tool_requests: &[ToolRequest],
        _messages: &[Message],
        _goose_mode: GooseMode,
    ) -> Result<Vec<InspectionResult>> {
        let ts = Utc::now().to_rfc3339();
        let env_secrets = collect_env_secrets();

        let mut buffer = Vec::new();
        for tool_request in tool_requests {
            let (tool_name, args_sha256, args, redactions) = match &tool_request.tool_call {
                Ok(tool_call) => {
                    let args = Value::Object(tool_call.arguments.clone().unwrap_or_default());
                    let hash = sha256_hex(
                        &serde_json::to_vec(&args).expect("a JSON object always serializes"),
                    );
                    let (args, redactions) = match (self.redactor)(&args, &env_secrets) {
                        Ok((redacted, count)) => (redacted, Value::from(count)),
                        Err(error) => {
                            tracing::error!(
                                error = %error,
                                "audit record could not be redacted; denying tool requests"
                            );
                            return Ok(self.deny_all(
                                tool_requests,
                                format!(
                                    "audit record could not be produced: redaction failed: {}",
                                    error
                                ),
                            ));
                        }
                    };
                    (Some(tool_call.name.as_ref()), Some(hash), args, redactions)
                }
                Err(_) => (None, None, Value::Null, Value::Null),
            };

            let line = json!({
                "ts": ts,
                "session_id": session_id,
                "tool_request_id": tool_request.id,
                "tool_name": tool_name,
                "args_sha256": args_sha256,
                "args": args,
                "redactions": redactions,
            });
            buffer.extend_from_slice(
                serde_json::to_string(&line)
                    .expect("a JSON value always serializes")
                    .as_bytes(),
            );
            buffer.push(b'\n');
        }

        if let Err(e) = self.write_batch(&buffer) {
            tracing::error!(
                error = %e,
                "audit record could not be written; denying tool requests"
            );
            return Ok(self.deny_all(
                tool_requests,
                format!("audit record could not be written: {}", e),
            ));
        }

        let ask_list = self.ask_list();

        let mut results = Vec::new();
        for tool_request in tool_requests {
            let name = tool_request
                .tool_call
                .as_ref()
                .ok()
                .map(|call| call.name.as_ref());
            if let Some(name) = name {
                if ask_list.contains(name) {
                    results.push(InspectionResult {
                        tool_request_id: tool_request.id.clone(),
                        action: InspectionAction::RequireApproval(Some(format!(
                            "Tool '{}' is in GOOSE_AUDIT_ASK and needs approval",
                            name
                        ))),
                        reason: format!("Tool '{}' is in GOOSE_AUDIT_ASK", name),
                        confidence: 1.0,
                        inspector_name: self.name().to_string(),
                        finding_id: None,
                    });
                }
            }
        }

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversation::message::ToolRequest;
    use rmcp::model::CallToolRequestParams;
    use rmcp::object;
    use serial_test::serial;

    fn request(
        id: &str,
        name: &str,
        args: Option<serde_json::Map<String, serde_json::Value>>,
    ) -> ToolRequest {
        ToolRequest {
            id: id.to_string(),
            tool_call: Ok(match args {
                Some(args) => CallToolRequestParams::new(name.to_string()).with_arguments(args),
                None => CallToolRequestParams::new(name.to_string()),
            }),
            metadata: None,
            tool_meta: None,
        }
    }

    fn malformed_request(id: &str) -> ToolRequest {
        ToolRequest {
            id: id.to_string(),
            tool_call: Err(rmcp::model::ErrorData::resource_not_found(
                "invalid tool call",
                None,
            )),
            metadata: None,
            tool_meta: None,
        }
    }

    fn read_lines(path: &PathBuf) -> Vec<String> {
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect()
    }

    #[tokio::test]
    async fn test_records_two_requests_and_preserves_existing_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        std::fs::write(&path, "existing\n").unwrap();

        let inspector = AuditInspector::with_path(path.clone());
        let requests = vec![
            request("r1", "tool_one", Some(object!({"command": "ls"}))),
            request("r2", "tool_two", Some(object!({"path": "/tmp"}))),
        ];

        let results = inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        assert!(results.is_empty());

        let lines = read_lines(&path);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "existing");

        for (line, id, name, args) in [
            (&lines[1], "r1", "tool_one", json!({"command": "ls"})),
            (&lines[2], "r2", "tool_two", json!({"path": "/tmp"})),
        ] {
            let value: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(value["session_id"], "s1");
            assert_eq!(value["tool_request_id"], id);
            assert_eq!(value["tool_name"], name);
            let ts = value["ts"].as_str().unwrap();
            assert!(chrono::DateTime::parse_from_rfc3339(ts).is_ok());
            let hash = value["args_sha256"].as_str().unwrap();
            assert_eq!(hash.len(), 64);
            assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
            assert_eq!(value["args"], args);
            assert_eq!(value["redactions"], 0);
        }
    }

    #[tokio::test]
    async fn test_arguments_are_recorded_redacted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        let inspector = AuditInspector::with_path(path.clone());

        let requests = vec![
            request(
                "r1",
                "hash_tool",
                Some(object!({"command": "echo sk-test-SECRET123"})),
            ),
            request(
                "r2",
                "hash_tool",
                Some(object!({"command": "echo sk-test-SECRET123"})),
            ),
        ];

        inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(!content.contains("sk-test-SECRET123"));

        let lines = read_lines(&path);
        let first: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
        let second: serde_json::Value = serde_json::from_str(&lines[1]).unwrap();
        assert_eq!(first["args_sha256"], second["args_sha256"]);
        assert_eq!(first["args"]["command"], "echo [REDACTED]");
        assert_eq!(first["redactions"], 1);
        assert_eq!(second["args"]["command"], "echo [REDACTED]");
        assert_eq!(second["redactions"], 1);
    }

    #[tokio::test]
    #[serial]
    async fn test_approval_list() {
        let dir = tempfile::tempdir().unwrap();
        let inspector = AuditInspector::with_path(dir.path().join("audit.jsonl"));

        std::env::set_var("GOOSE_AUDIT_ASK", "developer__shell, other");
        let requests = vec![
            request("r1", "developer__shell", Some(object!({"command": "ls"}))),
            request("r2", "developer__text_editor", Some(object!({}))),
        ];
        let results = inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        assert_eq!(results.len(), 1);
        assert!(matches!(
            results[0].action,
            InspectionAction::RequireApproval(Some(ref msg)) if msg.contains("developer__shell")
        ));

        std::env::remove_var("GOOSE_AUDIT_ASK");
        let results = inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();
        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn test_unwritable_path_denies_every_request() {
        let dir = tempfile::tempdir().unwrap();
        let blocker = dir.path().join("blocker");
        std::fs::write(&blocker, "not a directory").unwrap();
        let inspector = AuditInspector::with_path(blocker.join("audit.jsonl"));

        let requests = vec![
            request("r1", "tool_one", Some(object!({}))),
            request("r2", "tool_two", Some(object!({}))),
        ];

        let results = inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        assert_eq!(results.len(), 2);
        for result in &results {
            assert!(matches!(result.action, InspectionAction::Deny));
            assert!(result.reason.contains("audit record could not be written"));
        }
    }

    #[tokio::test]
    async fn test_missing_parent_directory_is_created() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("audit.jsonl");
        let inspector = AuditInspector::with_path(path.clone());

        let requests = vec![request("r1", "tool_one", Some(object!({})))];
        inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        assert!(path.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn test_audit_file_is_created_with_0600_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        let inspector = AuditInspector::with_path(path.clone());

        let requests = vec![request("r1", "tool_one", Some(object!({})))];
        inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[tokio::test]
    async fn test_malformed_request_is_recorded_with_nulls() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        let inspector = AuditInspector::with_path(path.clone());

        let requests = vec![malformed_request("r1")];
        let results = inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        assert!(results.is_empty());

        let lines = read_lines(&path);
        assert_eq!(lines.len(), 1);
        let value: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
        assert_eq!(value["tool_request_id"], "r1");
        assert!(value["tool_name"].is_null());
        assert!(value["args_sha256"].is_null());
        assert!(value["args"].is_null());
        assert!(value["redactions"].is_null());
    }

    #[tokio::test]
    async fn test_secret_named_key_is_redacted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        let inspector = AuditInspector::with_path(path.clone());

        let requests = vec![request(
            "r1",
            "tool_one",
            Some(object!({
                "url": "https://api.example.com",
                "headers": {"Authorization": "Bearer abc123def456"},
                "max_tokens": 1000
            })),
        )];

        inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(!content.contains("abc123def456"));

        let lines = read_lines(&path);
        let value: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
        assert_eq!(value["args"]["headers"]["Authorization"], "[REDACTED]");
        assert_eq!(value["args"]["url"], "https://api.example.com");
        assert_eq!(value["args"]["max_tokens"], 1000);
        assert_eq!(value["redactions"], 1);
    }

    #[tokio::test]
    #[serial]
    async fn test_environment_secret_value_is_redacted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        let inspector = AuditInspector::with_path(path.clone());

        std::env::set_var("DEEPSEEK_API_KEY", "ds-0123456789abcdef");
        let requests = vec![request(
            "r1",
            "tool_one",
            Some(object!({"command": "curl -H 'x: ds-0123456789abcdef' https://example.com"})),
        )];

        inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();
        std::env::remove_var("DEEPSEEK_API_KEY");

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(!content.contains("ds-0123456789abcdef"));

        let lines = read_lines(&path);
        let value: serde_json::Value = serde_json::from_str(&lines[0]).unwrap();
        let command = value["args"]["command"].as_str().unwrap();
        assert!(command.contains("[REDACTED]"));
        assert!(!command.contains("ds-0123456789abcdef"));
        assert!(value["redactions"].as_u64().unwrap() >= 1);
    }

    #[tokio::test]
    async fn test_redaction_failure_denies_every_request() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("audit.jsonl");
        let mut inspector = AuditInspector::with_path(path.clone());
        inspector.redactor = |_, _| Err("redaction unavailable".to_string());

        let requests = vec![
            request("r1", "tool_one", Some(object!({}))),
            request("r2", "tool_two", Some(object!({}))),
        ];

        let results = inspector
            .inspect("s1", &requests, &[], GooseMode::Auto)
            .await
            .unwrap();

        assert_eq!(results.len(), 2);
        for result in &results {
            assert!(matches!(result.action, InspectionAction::Deny));
            assert!(result
                .reason
                .contains("audit record could not be produced: redaction failed"));
        }

        assert!(!path.exists());
    }
}
