# Third-party software

MCP Lens is Apache-2.0 licensed. Its dependencies retain their own licenses.

Every binary archive includes `THIRD_PARTY_NOTICES.md` and a `third-party/`
directory containing the original dependency license, copyright and notice files,
an inventory with SHA-256 digests, and the Rust standard library notices from the
exact build toolchain. The inventory includes all Cargo.lock platforms and build
dependencies, so it may include software absent from a particular executable.

`scripts/notices.py` generates this material from locked Cargo metadata and the
installed toolchain. Packaging fails if any dependency has no license text.
`scripts/verify_archive.py` checks the inventory and the archive before release.
For upstream crate packages that omit their workspace license files, reviewed
overrides in `licenses/` retain the texts from the exact upstream VCS commit.
For source builds, Cargo retrieves the upstream dependency packages; retain the
reviewed overrides as well when redistributing source that needs those notices.

Do not remove upstream copyright notices or substitute this project's license
for a dependency's license. Changing a dependency requires reviewing its license
and regenerating the release notices.
