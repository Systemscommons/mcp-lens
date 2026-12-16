use crate::analyzer::{Check, mixed};
use serde_json::Value;
use std::collections::HashSet;

fn escape(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

// Only descend through schema keywords. Examples and defaults are instance data.
fn walk<'a>(
    s: &'a Value,
    path: String,
    depth: usize,
    nodes: &mut Vec<(String, &'a Value, usize)>,
) -> Result<(), ()> {
    if depth > 32 || nodes.len() >= 2048 || path.len() > 4096 {
        return Err(());
    }
    nodes.push((path.clone(), s, depth));
    if let Some(obj) = s.as_object() {
        for (key, v) in obj {
            match key.as_str() {
                "properties" | "patternProperties" | "$defs" | "definitions"
                | "dependentSchemas" => {
                    if let Some(map) = v.as_object() {
                        for (k, x) in map {
                            walk(x, format!("{path}/{key}/{}", escape(k)), depth + 1, nodes)?
                        }
                    }
                }
                "allOf" | "oneOf" | "anyOf" | "prefixItems" => {
                    if let Some(list) = v.as_array() {
                        for (i, x) in list.iter().enumerate() {
                            walk(x, format!("{path}/{key}/{i}"), depth + 1, nodes)?
                        }
                    }
                }
                "additionalProperties"
                | "unevaluatedProperties"
                | "unevaluatedItems"
                | "propertyNames"
                | "contains"
                | "items"
                | "if"
                | "then"
                | "else"
                | "not"
                | "contentSchema" => walk(v, format!("{path}/{key}"), depth + 1, nodes)?,
                _ => (),
            }
        }
    }
    Ok(())
}
pub fn inspect(c: &mut Check, s: &Value, key: &str) {
    let base = format!("/{key}");
    if !s.is_object() || key == "inputSchema" && s["type"] != "object" {
        c.add(3, &base, "Root does not match the MCP tool contract");
        if !s.is_object() {
            return;
        }
    }
    let mut nodes = vec![];
    if walk(s, String::new(), 0, &mut nodes).is_err() {
        c.add(
            8,
            &base,
            "Exceeded depth 32, 2048 nodes or 4096 pointer bytes",
        );
        return;
    }
    let mut targets = HashSet::new();
    let mut refs = HashSet::new();
    let scoped = nodes
        .iter()
        .any(|(p, v, _)| !p.is_empty() && v.get("$id").is_some());
    for (p, v, _) in &nodes {
        if let Some(d) = v.get("$schema")
            && !matches!(
                d.as_str(),
                Some(
                    "https://json-schema.org/draft/2020-12/schema"
                        | "https://json-schema.org/draft/2020-12/schema#"
                )
            )
        {
            c.add(
                5,
                &format!("{base}{p}/$schema"),
                "Only draft 2020-12 is inspected",
            );
            return;
        }
        targets.insert(format!("#{p}"));
        for k in ["$anchor", "$dynamicAnchor"] {
            if let Some(a) = v[k].as_str() {
                targets.insert(format!("#{a}"));
            }
        }
    }
    if let Err(e) = jsonschema::draft202012::meta::validate(s) {
        c.add(
            4,
            &format!("{base}{}", e.instance_path()),
            e.to_string()
                .chars()
                .take(240)
                .collect::<String>()
                .escape_debug()
                .to_string(),
        );
        return;
    }
    for (p, v, depth) in &nodes {
        let loc = format!("{base}{p}");
        for k in ["$ref", "$dynamicRef"] {
            if let Some(r) = v[k].as_str() {
                if scoped || !r.starts_with('#') || r.contains('%') {
                    c.add(
                        7,
                        &format!("{loc}/{k}"),
                        "External, encoded or resource-scoped reference left unresolved",
                    )
                } else if !targets.contains(r) {
                    c.add(
                        6,
                        &format!("{loc}/{k}"),
                        "No matching local schema pointer or anchor",
                    )
                }
                refs.insert(r);
            }
        }
        if let Some(props) = v["properties"].as_object() {
            if mixed(props.keys()) {
                c.add(12, &loc, "Properties mix hyphens and underscores")
            }
            for (name, x) in props {
                if x.is_object()
                    && x.get("$ref").is_none()
                    && x["description"]
                        .as_str()
                        .is_none_or(|d| d.trim().is_empty())
                {
                    c.add(
                        201,
                        &format!("{loc}/properties/{}", escape(name)),
                        "No inline parameter description",
                    )
                }
            }
        }
        if let Some(keys) = v["required"].as_array() {
            for (i, k) in keys.iter().enumerate() {
                if k.as_str().is_some_and(|n| v["properties"].get(n).is_none())
                    && ["allOf", "anyOf", "oneOf", "$ref", "patternProperties"]
                        .iter()
                        .all(|k| v.get(k).is_none())
                {
                    c.add(
                        202,
                        &format!("{loc}/required/{i}"),
                        "Required key absent from sibling properties",
                    )
                }
            }
        }
        if v["additionalProperties"] == true {
            c.add(203, &loc, "Explicitly accepts arbitrary keys")
        }
        if *depth == 12
            || ["allOf", "oneOf", "anyOf"]
                .iter()
                .any(|k| v[k].as_array().is_some_and(|a| a.len() > 8))
        {
            c.add(
                205,
                &loc,
                "Depth 12 or more than eight composition branches",
            )
        }
        if v["type"] == "array" && v.get("maxItems").is_none() {
            c.add(206, &loc, "No explicit array size bound")
        }
    }
    if !scoped
        && refs.iter().all(|r| r.starts_with("#/") && !r.contains('%'))
        && let Some(defs) = s["$defs"].as_object()
    {
        for n in defs.keys() {
            let ptr = format!("/$defs/{}", escape(n));
            if !refs.iter().any(|r| r[1..].starts_with(&ptr)) {
                c.add(
                    204,
                    &format!("{base}{ptr}"),
                    "No direct local reference found",
                )
            }
        }
    }
}
