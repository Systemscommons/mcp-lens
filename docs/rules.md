# Diagnostic reference

Use the ID in a text or JSON report to find a suggested fix. Errors fail the default check. Warnings also fail in strict mode. Informational findings never affect the exit status.

ID | Severity | Check | Suggested action
---|---|---|---
ML001 | ERROR | Invalid tool field | Use the indicated JSON type
ML002 | ERROR | Missing input schema | Declare inputSchema with type object
ML003 | ERROR | Invalid schema root | Use a JSON object for each schema and set `"type": "object"` on inputs
ML004 | ERROR | Invalid JSON Schema | Correct the keyword according to draft 2020-12
ML005 | ERROR | Unsupported dialect | Supply a 2020-12 export for inspection
ML006 | ERROR | Unresolved local reference | Point to a schema in this document
ML007 | WARNING | Reference outside supported scope | Bundle references as local pointers before inspection
ML008 | ERROR | Inspection limit reached | Split or simplify the schema
ML010 | WARNING | Unusual name | Use 1–128 ASCII letters, digits, dots, underscores or hyphens
ML011 | WARNING | Duplicate name | Give each tool a distinct case-sensitive identifier
ML012 | INFO | Mixed naming styles | Review separator consistency
ML101 | WARNING | Uninformative description | Describe the action, target and result
ML102 | INFO | Long description | Move extended examples to documentation
ML103 | INFO | Similar description | Explain what distinguishes these tools
ML201 | INFO | Undocumented property | Explain the parameter purpose and units
ML202 | INFO | Required key without local declaration | Check composed schemas or define it in properties
ML203 | INFO | Open object | Confirm arbitrary extra keys are intentional
ML204 | INFO | Possibly unused definition | Check references before removing it
ML205 | INFO | Complex schema | Review nesting or split alternatives
ML206 | INFO | Unbounded collection | Consider maxItems where the service imposes limits
ML301 | WARNING | Broad capability | Review permissions and document enforced boundaries
ML302 | INFO | Destructive action | Document scope, confirmation and recovery

## Interpreting signals

ML010 checks 1–128 ASCII letters, digits, dot, underscore and hyphen. ML011 compares exact strings. ML012 compares hyphen-only and underscore-only separators among siblings.

ML101 checks fewer than five normalized characters, absent text, name repetition and a short generic phrase list. ML102 starts above 2000 characters. ML103 ignores punctuation, case and whitespace. These English-oriented checks cannot evaluate semantic equivalence.

ML202 is advisory because required keys can be supplied without a `properties` declaration. ML204 looks for direct references to root `$defs`. ML205 triggers at depth 12 or above eight alternatives. ML206 checks explicit array types without `maxItems`.

ML301 matches phrases such as “any file”, “execute shell” and “dump secrets” in names or descriptions. ML302 looks for destructive words without confirmation or recovery terms. Negation, synonyms and actual authorization are outside these checks. Review the server implementation before trusting any capability.
