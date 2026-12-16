# Security policy

## Report a vulnerability

[Send a private report to Systems Commons](https://github.com/Systemscommons/mcp-lens/security/advisories/new). Include the MCP Lens version, platform, impact and a minimal sanitized reproduction. Keep sensitive details out of public issues and pull requests. Never include credentials or customer exports.

During the 0.x series, security fixes target the latest source revision. Older releases do not have separate maintenance branches.

GitHub vulnerability alerts, Dependabot security updates, secret scanning and
secret push protection are enabled. CI checks the locked dependency graph
against RustSec and audits the Python example requirements (including resolved
transitive dependencies) with pip-audit on pull requests, main pushes and a weekly schedule. Release
archives include dependency notices and signed GitHub build provenance; use the
verification command in the release notes before trusting a downloaded binary.

## Handling untrusted exports

Tool names, schema values and paths can appear in reports. Review reports before sharing them or uploading them as CI artifacts. Run inspection with limited privileges and resource limits.

MCP Lens never runs the tools in an export. A passing result says nothing about the permissions or runtime behavior of the server. Review the server separately before granting access.
