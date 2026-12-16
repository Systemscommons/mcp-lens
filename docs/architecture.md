# How MCP Lens inspects an export

## Input and tool metadata

The CLI reads a single JSON document with `serde_json`. The parser’s recursion limit stays enabled. For repeated keys in one object, the final value wins. The CLI keeps the original envelope path so a finding such as `/result/tools/2/name` points to the third tool in the supplied response.

The analyzer checks the core tool fields and compares names and descriptions within one export. Optional annotations, icons and transport fields fall outside the current checks.

The [MCP tool definitions](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/schema/2026-07-28/schema.ts) require an object-typed input. Output schema objects may describe any JSON type. The [naming guidance](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) recommends length, character set and uniqueness. Violations produce warnings. Descriptions are optional.

## Schema checks

The walker visits known schema keywords and skips instance data such as examples and defaults. The [draft 2020-12 meta-validator](https://docs.rs/jsonschema/0.66.1/jsonschema/draft202012/meta/index.html) reports the first meta-schema error per root. This check cannot prove satisfiability or verify every format. MCP Lens separately checks `pattern` and `patternProperties` syntax with `regress` in ECMAScript Unicode mode. It never runs those patterns on instance data.

Local pointers and anchors resolve from the nearest `$id` resource after percent decoding. An index checks that targets exist without expanding cycles. The index includes dynamic anchor names but cannot model runtime scope. References into custom keyword locations may be unknown. Nonempty URI references that do not start with `#` produce ML007, even if a matching resource URI appears in the document. No network or file resolver is enabled.

## Limits and reporting

| Scope | Limit | Result when exceeded |
| --- | --- | --- |
| Document | 4 MiB or 4,096 tools | Exit 2 |
| Report | 10,000 findings | Exit 2 |
| Schema | 2,048 nodes or depth 32 | ML008 |
| Relative schema pointer or pattern | 4,096 bytes each | ML008 |
| Tool label in a finding | 129 characters | Label truncated |

ML005 and ML008 indicate incomplete inspection. They do not establish that the tool violates the protocol. The reporter applies the selected failure threshold after assigning severities. See the [rule catalog](rules.md) for individual checks.
