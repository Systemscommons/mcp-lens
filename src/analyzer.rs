use crate::{Finding, Report, schema};
use serde_json::Value;
use std::collections::HashSet;
pub struct Check<'a> {
    pub report: &'a mut Report,
    name: Option<&'a str>,
    base: String,
}
impl Check<'_> {
    pub fn add(&mut self, id: u16, path: &str, detail: impl Into<String>) {
        let (level, title, remediation) = match id {
            1 => ("ERROR", "Invalid tool field", "Use the indicated JSON type"),
            2 => (
                "ERROR",
                "Missing input schema",
                "Declare inputSchema with type object",
            ),
            3 => (
                "ERROR",
                "Invalid schema root",
                "Use an object schema and specify type object for inputs",
            ),
            4 => (
                "ERROR",
                "Invalid JSON Schema",
                "Correct the keyword according to draft 2020-12",
            ),
            5 => (
                "ERROR",
                "Unsupported dialect",
                "Supply a 2020-12 export for inspection",
            ),
            6 => (
                "ERROR",
                "Unresolved local reference",
                "Point to a schema in this document",
            ),
            7 => (
                "WARNING",
                "Reference outside supported scope",
                "Bundle references as local pointers before inspection",
            ),
            8 => (
                "ERROR",
                "Inspection limit reached",
                "Split or simplify the schema",
            ),
            10 => (
                "WARNING",
                "Unusual name",
                "Use 1–128 ASCII letters, digits, dots, underscores or hyphens",
            ),
            11 => (
                "WARNING",
                "Duplicate name",
                "Give each tool a distinct case-sensitive identifier",
            ),
            12 => (
                "INFO",
                "Mixed naming styles",
                "Review separator consistency",
            ),
            101 => (
                "WARNING",
                "Uninformative description",
                "Describe the action, target and result",
            ),
            102 => (
                "INFO",
                "Long description",
                "Move extended examples to documentation",
            ),
            103 => (
                "INFO",
                "Similar description",
                "Explain what distinguishes these tools",
            ),
            201 => (
                "INFO",
                "Undocumented property",
                "Explain the parameter purpose and units",
            ),
            202 => (
                "INFO",
                "Required key without local declaration",
                "Check composed schemas or define it in properties",
            ),
            203 => (
                "INFO",
                "Open object",
                "Confirm arbitrary extra keys are intentional",
            ),
            204 => (
                "INFO",
                "Possibly unused definition",
                "Check references before removing it",
            ),
            205 => (
                "INFO",
                "Complex schema",
                "Review nesting or split alternatives",
            ),
            206 => (
                "INFO",
                "Unbounded collection",
                "Consider maxItems where the service imposes limits",
            ),
            301 => (
                "WARNING",
                "Broad capability",
                "Review permissions and document enforced boundaries",
            ),
            302 => (
                "INFO",
                "Destructive action",
                "Document scope, confirmation and recovery",
            ),
            _ => unreachable!(),
        };
        let r = &mut self.report;
        match level {
            "ERROR" => r.errors += 1,
            "WARNING" => r.warnings += 1,
            _ => r.info += 1,
        }
        if r.findings.len() < 10000 {
            r.findings.push(Finding {
                rule: format!("ML{id:03}"),
                severity: level,
                title,
                explanation: detail.into(),
                remediation,
                tool: self.name.map(|s| s.chars().take(129).collect()),
                pointer: format!("{}{path}", self.base),
            });
        }
    }
}
pub fn mixed(names: impl Iterator<Item = impl AsRef<str>>) -> bool {
    let (mut dash, mut under) = (false, false);
    for name in names {
        let n = name.as_ref();
        dash |= n.contains('-') && !n.contains('_');
        under |= n.contains('_') && !n.contains('-');
    }
    dash && under
}
pub fn inspect(tools: &[Value], path: &str, r: &mut Report) -> Result<(), String> {
    let mut names = HashSet::new();
    let mut descriptions = HashSet::new();
    let inconsistent = mixed(tools.iter().filter_map(|t| t["name"].as_str()));
    for (i, t) in tools.iter().enumerate() {
        let name = t["name"].as_str();
        let mut c = Check {
            report: r,
            name,
            base: format!("{path}/{i}"),
        };
        if i == 0 && inconsistent {
            c.add(12, "", "Tool names mix underscores and hyphens")
        }
        if !t.is_object() {
            c.add(1, "", "Expected a tool object");
            continue;
        }
        if let Some(n) = name {
            if n.is_empty()
                || n.len() > 128
                || !n
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            {
                c.add(10, "/name", "Name falls outside MCP recommendations")
            }
            if !names.insert(n) {
                c.add(11, "/name", "Earlier tool has the same identifier")
            }
        } else {
            c.add(1, "/name", "Expected a string name")
        }
        let d = t["description"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_lowercase();
        let normalized = d
            .split(|x: char| !x.is_alphanumeric())
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if t.get("description").is_some() && !t["description"].is_string() {
            c.add(1, "/description", "Expected a string")
        } else if normalized.chars().count() < 5
            || matches!(
                normalized.as_str(),
                "does something" | "do something" | "a tool" | "test tool" | "helper function"
            )
            || name.is_some_and(|n| normalized == n.to_lowercase().replace(['_', '-'], " "))
        {
            c.add(
                101,
                "/description",
                "Absent, extremely short, generic or repeats the name",
            )
        }
        if d.chars().count() > 2000 {
            c.add(102, "/description", "Over 2000 characters")
        }
        if !normalized.is_empty() && !descriptions.insert(normalized) {
            c.add(
                103,
                "/description",
                "Same wording after case and punctuation normalization",
            )
        }
        let capability = format!(
            "{} {d}",
            name.unwrap_or("").to_lowercase().replace(['_', '-'], " ")
        );
        for phrase in [
            "arbitrary command",
            "any command",
            "execute shell",
            "run shell",
            "any file",
            "entire filesystem",
            "unrestricted",
            "delete all",
            "dump secrets",
            "export passwords",
            "read secrets",
            "full access",
        ] {
            if capability.contains(phrase) {
                c.add(301, "", format!("Review wording matching '{phrase}'"));
                break;
            }
        }
        if capability
            .split_whitespace()
            .any(|w| matches!(w, "delete" | "purge" | "erase" | "destroy" | "wipe"))
            && !["confirm", "undo", "irreversible", "recover"]
                .iter()
                .any(|s| d.contains(s))
        {
            c.add(302, "", "Destructive wording without clear recovery terms")
        }
        for key in ["inputSchema", "outputSchema"] {
            if let Some(s) = t.get(key) {
                schema::inspect(&mut c, s, key)
            } else if key == "inputSchema" {
                c.add(2, "", "Tool lacks inputSchema")
            }
        }
        if c.report.errors + c.report.warnings + c.report.info > 10000 {
            return Err("more than 10000 findings".into());
        }
    }
    Ok(())
}
