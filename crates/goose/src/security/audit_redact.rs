use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{Map, Value};

const MAX_STRING_CHARS: usize = 2000;

const SECRET_KEY_WORDS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "apikey",
    "authorization",
    "cookie",
    "credential",
    "privatekey",
    "accesskey",
    "sessionkey",
];

struct Patterns {
    sk_token: Regex,
    github_pat: Regex,
    aws_access_key: Regex,
    slack_token: Regex,
    google_api_key: Regex,
    jwt: Regex,
    bearer: Regex,
    pem_private_key: Regex,
    url_credentials: Regex,
    assignment: Regex,
    cli_flag: Regex,
    email: Regex,
}

impl Patterns {
    fn compile() -> Result<Self, String> {
        Ok(Self {
            sk_token: compile_pattern(r"sk-[A-Za-z0-9_-]{8,}")?,
            github_pat: compile_pattern(
                r"gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}",
            )?,
            aws_access_key: compile_pattern(r"(?:AKIA|ASIA)[0-9A-Z]{16}")?,
            slack_token: compile_pattern(r"xox[abprs]-[A-Za-z0-9-]{10,}")?,
            google_api_key: compile_pattern(r"AIza[0-9A-Za-z_-]{35}")?,
            jwt: compile_pattern(r"eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}")?,
            bearer: compile_pattern(r"(?i)(Bearer)[ \t]+[A-Za-z0-9._~+/=-]+")?,
            pem_private_key: compile_pattern(
                r"-----BEGIN[ \t]*[A-Za-z0-9 ]*PRIVATE[ \t]+KEY-----[A-Za-z0-9+/= \r\n]*?-----END[ \t]*[A-Za-z0-9 ]*PRIVATE[ \t]+KEY-----",
            )?,
            url_credentials: compile_pattern(r"([A-Za-z][A-Za-z0-9+.-]*://)[^/@ \t]+:[^/@ \t]+@")?,
            assignment: compile_pattern(
                r"(?i)(^|[^A-Za-z0-9_-])(password|passwd|pwd|secret|token|api[_-]?key|access[_-]?key)([ \t]*[=:][ \t]*)[^ \t;,|&]+",
            )?,
            cli_flag: compile_pattern(
                r"(--password|--token|--secret|--api-key)([ \t]*=[ \t]*|[ \t]+)[^ \t]+",
            )?,
            email: compile_pattern(
                r"([A-Za-z0-9._%+-])[A-Za-z0-9._%+-]*@([A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,})",
            )?,
        })
    }
}

fn compile_pattern(pattern: &str) -> Result<Regex, String> {
    Regex::new(pattern)
        .map_err(|err| format!("failed to compile redaction pattern `{pattern}`: {err}"))
}

static PATTERNS: Lazy<Result<Patterns, String>> = Lazy::new(Patterns::compile);

/// Returns the redacted copy of `args` and the number of masked values.
///
/// Redaction runs in the D-C order: secret-named keys, exact environment secret values
/// (longest first), known token formats, e-mail addresses, then truncation. A redaction
/// step that cannot run (a pattern fails to compile) is reported as an error instead of
/// panicking.
pub(crate) fn redact_args(args: &Value, env_secrets: &[String]) -> Result<(Value, usize), String> {
    let patterns = match &*PATTERNS {
        Ok(patterns) => patterns,
        Err(err) => return Err(err.clone()),
    };

    let mut secrets: Vec<&str> = env_secrets.iter().map(String::as_str).collect();
    secrets.sort_by_key(|secret| std::cmp::Reverse(secret.chars().count()));

    Ok(redact_value(args, &secrets, patterns))
}

fn redact_value(value: &Value, env_secrets: &[&str], patterns: &Patterns) -> (Value, usize) {
    match value {
        Value::Object(map) => {
            let mut redacted = Map::new();
            let mut count = 0;
            for (key, value) in map {
                if is_secret_named_key(key) {
                    let (value, masked) = redact_all_strings(value);
                    redacted.insert(key.clone(), value);
                    count += masked;
                } else {
                    let (value, masked) = redact_value(value, env_secrets, patterns);
                    redacted.insert(key.clone(), value);
                    count += masked;
                }
            }
            (Value::Object(redacted), count)
        }
        Value::Array(values) => {
            let mut redacted = Vec::with_capacity(values.len());
            let mut count = 0;
            for value in values {
                let (value, masked) = redact_value(value, env_secrets, patterns);
                redacted.push(value);
                count += masked;
            }
            (Value::Array(redacted), count)
        }
        Value::String(string) => {
            let (string, count) = redact_string(string, env_secrets, patterns);
            (Value::String(string), count)
        }
        other => (other.clone(), 0),
    }
}

fn redact_all_strings(value: &Value) -> (Value, usize) {
    match value {
        Value::Object(map) => {
            let mut redacted = Map::new();
            let mut count = 0;
            for (key, value) in map {
                let (value, masked) = redact_all_strings(value);
                redacted.insert(key.clone(), value);
                count += masked;
            }
            (Value::Object(redacted), count)
        }
        Value::Array(values) => {
            let mut redacted = Vec::with_capacity(values.len());
            let mut count = 0;
            for value in values {
                let (value, masked) = redact_all_strings(value);
                redacted.push(value);
                count += masked;
            }
            (Value::Array(redacted), count)
        }
        Value::String(_) => (Value::String("[REDACTED]".to_string()), 1),
        other => (other.clone(), 0),
    }
}

fn redact_string(string: &str, env_secrets: &[&str], patterns: &Patterns) -> (String, usize) {
    let mut output = string.to_string();
    let mut count = 0;

    for secret in env_secrets {
        let occurrences = output.matches(secret).count();
        if occurrences > 0 {
            output = output.replace(secret, "[REDACTED]");
            count += occurrences;
        }
    }

    for pattern in [
        &patterns.sk_token,
        &patterns.github_pat,
        &patterns.aws_access_key,
        &patterns.slack_token,
        &patterns.google_api_key,
        &patterns.jwt,
        &patterns.pem_private_key,
    ] {
        count += replace_all_count(pattern, &mut output, "[REDACTED]");
    }

    count += replace_all_count(&patterns.bearer, &mut output, "${1} [REDACTED]");
    count += replace_all_count(&patterns.url_credentials, &mut output, "${1}[REDACTED]@");
    count += replace_all_count(&patterns.assignment, &mut output, "${1}${2}${3}[REDACTED]");
    count += replace_all_count(&patterns.cli_flag, &mut output, "${1}${2}[REDACTED]");
    count += replace_all_count(&patterns.email, &mut output, "${1}***@${2}");

    output = truncate_string(output);

    (output, count)
}

fn replace_all_count(pattern: &Regex, output: &mut String, replacement: &str) -> usize {
    let count = pattern.find_iter(output.as_str()).count();
    if count > 0 {
        let replaced = pattern
            .replace_all(output.as_str(), replacement)
            .into_owned();
        *output = replaced;
    }
    count
}

fn truncate_string(string: String) -> String {
    let char_count = string.chars().count();
    if char_count <= MAX_STRING_CHARS {
        return string;
    }
    let kept: String = string.chars().take(MAX_STRING_CHARS).collect();
    format!("{kept}…[truncated {} chars]", char_count - MAX_STRING_CHARS)
}

fn is_secret_named_key(key: &str) -> bool {
    let normalized: String = key
        .to_lowercase()
        .chars()
        .filter(|ch| *ch != '-' && *ch != '_')
        .collect();
    SECRET_KEY_WORDS
        .iter()
        .any(|word| normalized.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn redact(value: Value) -> (Value, usize) {
        redact_args(&value, &[]).unwrap()
    }

    fn redact_with_secrets(value: Value, secrets: &[&str]) -> (Value, usize) {
        let secrets: Vec<String> = secrets.iter().map(|s| s.to_string()).collect();
        redact_args(&value, &secrets).unwrap()
    }

    #[test]
    fn every_pattern_compiles() {
        assert!(
            Patterns::compile().is_ok(),
            "every redaction pattern must compile"
        );
    }

    #[test]
    fn secret_named_key_redacts_strings_and_keeps_non_strings() {
        let (out, count) = redact(json!({
            "url": "https://api.example.com",
            "headers": {"Authorization": "Bearer abc123def456"},
            "max_tokens": 1000,
            "active": true,
            "nothing": null
        }));

        assert_eq!(out["headers"]["Authorization"], "[REDACTED]");
        assert_eq!(out["url"], "https://api.example.com");
        assert_eq!(out["max_tokens"], json!(1000));
        assert_eq!(out["active"], json!(true));
        assert!(out["nothing"].is_null());
        assert_eq!(count, 1);
    }

    #[test]
    fn non_secret_key_string_is_kept() {
        let (out, count) = redact(json!({"command": "echo hello"}));
        assert_eq!(out["command"], "echo hello");
        assert_eq!(count, 0);
    }

    #[test]
    fn environment_secret_value_is_redacted() {
        let (out, count) = redact_with_secrets(
            json!({"command": "curl -H 'x: ds-0123456789abcdef' https://example.com"}),
            &["ds-0123456789abcdef"],
        );
        assert_eq!(
            out["command"],
            "curl -H 'x: [REDACTED]' https://example.com"
        );
        assert_eq!(count, 1);
    }

    #[test]
    fn unrelated_environment_secret_leaves_string_unchanged() {
        let (out, count) =
            redact_with_secrets(json!({"command": "echo hello"}), &["ds-0123456789abcdef"]);
        assert_eq!(out["command"], "echo hello");
        assert_eq!(count, 0);
    }

    #[test]
    fn token_formats_are_redacted() {
        let cases = [
            "sk-test-SECRET123",
            "ghp_ABCDEFGHIJKLMNOPQRSTUVWX",
            "github_pat_ABCDEFGHIJKLMNOPQRSTUVWX",
            "AKIA1234567890ABCDEF",
            "xoxb-1234567890",
            "AIza12345678901234567890123456789012345",
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTYifQ.abcdefgh",
            "-----BEGIN OPENSSH PRIVATE KEY-----\nAAAA\n-----END OPENSSH PRIVATE KEY-----",
        ];
        for input in cases {
            let (out, count) = redact(json!({"v": input}));
            assert_eq!(out["v"], "[REDACTED]", "input: {input}");
            assert_eq!(count, 1, "input: {input}");
        }
    }

    #[test]
    fn token_formats_negative() {
        let cases = [
            "sk-short",
            "ghp_short",
            "AKIA1234",
            "xoxb-short",
            "AIza12345",
            "eyJ.abc.def",
            "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----",
        ];
        for input in cases {
            let (out, count) = redact(json!({"v": input}));
            assert_eq!(out["v"], input, "input: {input}");
            assert_eq!(count, 0, "input: {input}");
        }
    }

    #[test]
    fn bearer_token_keeps_name() {
        let (out, count) = redact(json!({"v": "Authorization: Bearer abc123def456"}));
        assert_eq!(out["v"], "Authorization: Bearer [REDACTED]");
        assert_eq!(count, 1);
    }

    #[test]
    fn bearer_without_token_unchanged() {
        let (out, count) = redact(json!({"v": "Authorization: Bearer"}));
        assert_eq!(out["v"], "Authorization: Bearer");
        assert_eq!(count, 0);
    }

    #[test]
    fn url_credentials_are_redacted() {
        let (out, count) = redact(json!({"v": "https://user:pass@example.com/path"}));
        assert_eq!(out["v"], "https://[REDACTED]@example.com/path");
        assert_eq!(count, 1);
    }

    #[test]
    fn url_without_credentials_unchanged() {
        let (out, count) = redact(json!({"v": "https://example.com/path"}));
        assert_eq!(out["v"], "https://example.com/path");
        assert_eq!(count, 0);
    }

    #[test]
    fn assignment_is_redacted() {
        let (out, count) = redact(json!({"v": "password=hunter2secret"}));
        assert_eq!(out["v"], "password=[REDACTED]");
        assert_eq!(count, 1);
    }

    #[test]
    fn assignment_name_without_value_unchanged() {
        let (out, count) = redact(json!({"v": "password"}));
        assert_eq!(out["v"], "password");
        assert_eq!(count, 0);
    }

    #[test]
    fn cli_flag_is_redacted() {
        let (out, count) = redact(json!({"v": "curl --token abc123 https://example.com"}));
        assert_eq!(out["v"], "curl --token [REDACTED] https://example.com");
        assert_eq!(count, 1);
    }

    #[test]
    fn cli_flag_negative() {
        let (out, count) = redact(json!({"v": "curl --verbose https://example.com"}));
        assert_eq!(out["v"], "curl --verbose https://example.com");
        assert_eq!(count, 0);
    }

    #[test]
    fn email_is_masked() {
        let (out, count) = redact(json!({"to": "jane.doe@example.com"}));
        assert_eq!(out["to"], "j***@example.com");
        assert_eq!(count, 1);
    }

    #[test]
    fn non_email_unchanged() {
        let (out, count) = redact(json!({"to": "jane.doe"}));
        assert_eq!(out["to"], "jane.doe");
        assert_eq!(count, 0);
    }

    #[test]
    fn long_string_is_truncated_after_redaction() {
        let long = "a".repeat(2500);
        let (out, count) = redact(json!({"v": long}));
        let expected = format!("{}…[truncated 500 chars]", "a".repeat(2000));
        assert_eq!(out["v"], expected);
        assert_eq!(count, 0);
    }

    #[test]
    fn short_string_not_truncated() {
        let short = "a".repeat(2000);
        let (out, count) = redact(json!({"v": short.clone()}));
        assert_eq!(out["v"], short);
        assert_eq!(count, 0);
    }

    #[test]
    fn redaction_recurses_into_nested_objects_and_arrays() {
        let (out, count) = redact(json!({
            "steps": [
                {"command": "echo sk-test-SECRET123"},
                {"nested": {"password": "hunter2"}}
            ],
            "meta": {"contact": "jane.doe@example.com"}
        }));

        assert_eq!(out["steps"][0]["command"], "echo [REDACTED]");
        assert_eq!(out["steps"][1]["nested"]["password"], "[REDACTED]");
        assert_eq!(out["meta"]["contact"], "j***@example.com");
        assert_eq!(count, 3);
    }
}
