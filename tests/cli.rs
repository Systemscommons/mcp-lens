use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mcp-lens"))
}
fn run(data: &str, args: &[&str], code: i32) -> String {
    let mut p = cli()
        .args(["check", "-"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    p.stdin.take().unwrap().write_all(data.as_bytes()).unwrap();
    let o = p.wait_with_output().unwrap();
    assert_eq!(o.status.code(), Some(code), "{o:?}");
    String::from_utf8(o.stdout).unwrap()
}
fn ids(v: Value) -> Vec<String> {
    let r: Value = serde_json::from_str(&run(
        &v.to_string(),
        &["--format", "json", "--fail-on", "never"],
        0,
    ))
    .unwrap();
    r["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["rule"].as_str().unwrap().to_string())
        .collect()
}
fn tool() -> Value {
    json!({"name":"get.A-1_b","description":"Return the current balance.","inputSchema":{"type":"object"}})
}
#[test]
fn envelopes() {
    for v in [
        json!([tool()]),
        json!({"tools":[tool()]}),
        json!({"result":{"tools":[tool()]}}),
    ] {
        assert!(ids(v).is_empty())
    }
    for bad in ["", "{", "null", "{}", "42", r#"{"tools":{}}"#] {
        run(bad, &[], 2);
    }
}
#[test]
fn thresholds() {
    let d = r#"[{"name":"hello","inputSchema":{"type":"object"}}]"#;
    assert!(run(d, &[], 0).contains("WARNING ML101"));
    run(d, &["--strict"], 1);
    run(d, &["--fail-on", "warning"], 1);
    run(d, &["--fail-on", "error"], 0);
    run("garbage", &["--fail-on", "never"], 2);
    run("[{}]", &[], 1);
    run("", &["--bad"], 2);
    run("", &["--strict", "--fail-on", "never"], 2);
    assert!(!run(d, &["--quiet"], 0).contains("ML101"));
}
#[test]
fn names() {
    for n in ["", "a b", "a/b", &"x".repeat(129)] {
        let mut t = tool();
        t["name"] = json!(n);
        assert!(ids(json!([t])).contains(&"ML010".into()))
    }
    let mut t = tool();
    assert!(ids(json!([t, t])).contains(&"ML011".into()));
    t["name"] = json!("GET.A-1_b");
    assert!(!ids(json!([tool(), t])).contains(&"ML011".into()));
}
#[test]
fn descriptions() {
    for d in [
        "",
        "Does something.",
        "hi",
        &"x".repeat(2001),
        "Execute arbitrary commands",
    ] {
        let mut t = tool();
        t["description"] = json!(d);
        assert!(
            ids(json!([t]))
                .iter()
                .any(|x| matches!(x.as_str(), "ML101" | "ML102" | "ML301"))
        )
    }
}
fn schema(s: Value) -> Vec<String> {
    let mut t = tool();
    t["inputSchema"] = s;
    ids(json!([t]))
}
#[test]
fn valid_schemas() {
    for s in [
        json!({"type":"object","$schema":"https://json-schema.org/draft/2020-12/schema","properties":{"a":true},"examples":[{"$ref":"#bad"}]}),
        json!({"type":"object","$defs":{"a/b":{"type":"number"}},"properties":{"x":{"$ref":"#/$defs/a~1b"}}}),
        json!({"type":"object","$anchor":"root","properties":{"x":{"$ref":"#root"}}}),
    ] {
        assert!(schema(s).is_empty())
    }
}
#[test]
fn invalid_schemas() {
    for (s, id) in [
        (json!({}), "ML003"),
        (json!({"type":"object","properties":{"a":2}}), "ML004"),
        (json!({"type":"object","required":[1]}), "ML004"),
        (json!({"type":"object","required":["a","a"]}), "ML004"),
        (json!({"type":"object","required":["a"]}), "ML202"),
        (json!({"type":"object","$schema":"urn:test"}), "ML005"),
        (json!({"type":"object","$ref":"#/missing"}), "ML006"),
        (
            json!({"type":"object","$ref":"https://example.invalid/schema"}),
            "ML007",
        ),
        (json!({"type":"object","$ref":"file:///missing"}), "ML007"),
    ] {
        assert!(schema(s.clone()).contains(&id.into()), "{s}")
    }
    let mut t = tool();
    t["outputSchema"] = json!({"type":"invalid"});
    assert!(ids(json!([t])).contains(&"ML004".into()))
}
#[test]
fn limits() {
    let mut s = json!(true);
    for _ in 0..35 {
        s = json!({"not":s})
    }
    assert!(schema(json!({"type":"object","not":s})).contains(&"ML008".into()));
    assert!(schema(json!({"type":"object","anyOf":vec![true;2049]})).contains(&"ML008".into()))
}
#[test]
fn fixtures() {
    for (file, code) in [
        ("valid/search", 0),
        ("invalid/delete", 1),
        ("edge-cases/tree", 0),
        ("missing", 2),
    ] {
        assert_eq!(
            cli()
                .args(["check", &format!("fixtures/{file}.json"), "--strict"])
                .output()
                .unwrap()
                .status
                .code(),
            Some(code)
        )
    }
}
#[test]
fn report_contract() {
    let raw = run(
        include_str!("../fixtures/invalid/delete.json"),
        &["--format", "json"],
        1,
    );
    let r: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(r["failed"], true);
    assert_eq!(r["errors"], 1);
    assert_eq!(r["warnings"], 2);
    assert_eq!(r["info"], 1);
    assert!(
        r["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["rule"] == "ML002" && f["tool"] == "delete_all" && f["pointer"] == "/0")
    );
}
#[test]
fn review_hints() {
    let mut t = tool();
    t["name"] = json!("find-record");
    let mut u = tool();
    u["name"] = json!("get_record");
    u["inputSchema"] = json!({"type":"object","properties":{"ids":{"type":"array"}},"additionalProperties":true,"$defs":{"unused":true},"anyOf":vec![true;9]});
    let result = ids(json!([t, u]));
    for id in [
        "ML012", "ML103", "ML201", "ML203", "ML204", "ML205", "ML206",
    ] {
        assert!(result.contains(&id.into()), "{id}")
    }
}
