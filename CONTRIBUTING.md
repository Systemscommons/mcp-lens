# Contributing to MCP Lens

Documentation corrections, reproducible bug reports and code changes are welcome. Read the [code of conduct](CODE_OF_CONDUCT.md) before participating. Use [private reporting](SECURITY.md) for security issues.

## Report a diagnostic problem

Open a [bug report](https://github.com/Systemscommons/mcp-lens/issues/new/choose) with a small synthetic export, the command, the actual output and the expected result. Include the CLI version and platform. For compatibility issues, link the relevant MCP or JSON Schema clause. Remove credentials, customer data and internal identifiers.

## Propose a change

Discuss new dependencies, rules and changes to report fields or exit codes in an issue first. Explain the workflow and include a valid example that should pass.

1. Fork the repository and create a branch from `main`.
2. Follow the [development guide](docs/development.md). Keep inspection offline and deterministic.
3. For behavior changes, add a regression test and a valid counterexample. Update the [rule catalog](docs/rules.md) and [changelog](CHANGELOG.md) where relevant.
4. Open a pull request describing the impact, false-positive risks and platforms tested. Address review comments and ensure all five platform checks pass.
