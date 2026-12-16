# Security policy

## Report a vulnerability

[Send a private report to Systems Commons](https://github.com/Systemscommons/mcp-lens/security/advisories/new). Include the MCP Lens version, platform, impact and a minimal sanitized reproduction. Keep sensitive details out of public issues and pull requests. Never include credentials or customer exports.

During the 0.x series, security fixes target the latest source revision. Older releases do not have separate maintenance branches.

## Handling untrusted exports

Tool names, schema values and paths can appear in reports. Review reports before sharing them or uploading them as CI artifacts. Run inspection with limited privileges and resource limits.

MCP Lens never runs the tools in an export. A passing result says nothing about the permissions or runtime behavior of the server. Review the server separately before granting access.
