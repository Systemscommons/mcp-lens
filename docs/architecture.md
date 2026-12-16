# Inspection pipeline

1. main.rs uses clap for argument conflicts and serde_json for bounded input parsing. It retains envelope paths for JSON Pointers. Duplicate JSON object keys collapse to the last value. The parser's recursion limit remains enabled.
2. analyzer.rs checks core tool fields and maintains per-export name and description sets. The rule table supplies stable severity, title and remediation. Optional annotations, icons and transport fields are outside this release.
3. schema.rs enumerates schema positions, excluding instance data. It checks the MCP root contract and calls the [jsonschema draft meta-validator](https://docs.rs/jsonschema/0.66.1/jsonschema/draft202012/meta/index.html). Only the first meta-schema error per root is emitted. It never compiles a supplied schema against instances. Meta-validation does not prove satisfiability or check every format or regex.
4. A local index checks fragment pointers and anchors including dynamic anchor names without expanding cycles. Dynamic runtime scope is outside inspection. Nested resource IDs, percent-encoded fragments and external targets yield ML007. References into custom keyword locations may be unknown. No remote or file resolver is enabled.
5. The reporter applies the failure threshold separately from diagnostic severity. Paths refer to the original document or expected field. Tool labels are clipped to 129 characters.

Limits per document are 4096 tools and 10000 findings. Larger reports abort with exit 2. Each schema permits 2048 nodes, depth 32 and relative pointers up to 4096 bytes. ML008 marks incomplete inspection. ML005 and ML008 are analysis errors and do not establish protocol invalidity.

The [MCP 2026-07-28 tool definitions](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/schema/2026-07-28/schema.ts) require an object-typed input. Output schema objects may describe any JSON type. The [naming guidance](https://modelcontextprotocol.io/specification/2026-07-28/server/tools) uses SHOULD for length, character set and uniqueness. Lens warns on these. Descriptions are optional.
