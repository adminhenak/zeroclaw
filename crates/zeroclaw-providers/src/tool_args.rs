use serde_json::Value;

/// Attempt to validate and lightly repair a model-emitted tool-call `arguments`
/// string before sending it to upstream providers. Returns a string that is
/// guaranteed to parse as JSON (falls back to "{}" on failure).
pub fn sanitize_tool_arguments(input: &str) -> String {
    let raw = input.trim();
    if raw.is_empty() {
        return "{}".to_string();
    }

    // 1) Best case: already valid JSON.
    if serde_json::from_str::<Value>(raw).is_ok() {
        return raw.to_string();
    }

    // 2) Heuristics: common mistakes — single quotes, trailing commas,
    //    stray newlines, missing surrounding braces for object-like payloads.
    let mut candidate = raw.replace("'", "\"");
    candidate = candidate.replace('\n', " ").replace('\r', " ");

    // Remove trailing commas before object/array closers repeatedly.
    loop {
        let before = candidate.clone();
        candidate = candidate.replace(",}", "}").replace(",]", "]");
        if candidate == before {
            break;
        }
    }

    // If it looks like key: value pairs but lacks braces, wrap it.
    if candidate.contains(':') && !candidate.starts_with('{') && !candidate.starts_with('[')
    {
        candidate = format!("{{{}}}", candidate);
    }

    if serde_json::from_str::<Value>(&candidate).is_ok() {
        return candidate;
    }

    // 3) Try extracting a {...} substring if present.
    if let (Some(a), Some(b)) = (raw.find('{'), raw.rfind('}')) {
        if b > a {
            let sub = &raw[a..=b];
            if serde_json::from_str::<Value>(sub).is_ok() {
                return sub.to_string();
            }
        }
    }

    // 4) Give up: record a warning and return empty object.
    ::zeroclaw_log::record!(
        WARN,
        ::zeroclaw_log::Event::new(module_path!(), ::zeroclaw_log::Action::Reject)
            .with_outcome(::zeroclaw_log::EventOutcome::Failure)
            .with_attrs(::serde_json::json!({"malformed_tool_arguments": raw})),
        "providers: malformed tool-call arguments, defaulting to {}"
    );

    "{}".to_string()
}


#[cfg(test)]
mod tests {
    use super::sanitize_tool_arguments;
    use serde_json::Value;

    fn parse(v: &str) -> Value {
        serde_json::from_str(v).expect("should parse")
    }

    #[test]
    fn valid_pass_through() {
        let s = r#"{"a":1}"#;
        let out = sanitize_tool_arguments(s);
        assert_eq!(parse(&out), parse(s));
    }

    #[test]
    fn fixes_single_quotes() {
        let s = "{'a': 1}";
        let out = sanitize_tool_arguments(s);
        assert_eq!(parse(&out), parse("{\"a\": 1}"));
    }

    #[test]
    fn removes_trailing_commas() {
        let s = "{\"a\": 1,}";
        let out = sanitize_tool_arguments(s);
        assert_eq!(parse(&out), parse("{\"a\": 1}"));
    }

    #[test]
    fn extracts_embedded_braces() {
        let s = "prefix {\"x\":2} suffix";
        let out = sanitize_tool_arguments(s);
        assert_eq!(parse(&out), parse("{\"x\":2}"));
    }

    #[test]
    fn unrecoverable_returns_empty_object() {
        let s = "a:1, b:2"; // unquoted keys — heuristic cannot safely repair
        let out = sanitize_tool_arguments(s);
        assert_eq!(parse(&out), parse("{}"));
    }
}

