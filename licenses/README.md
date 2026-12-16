# Notice sources absent from published crate packages

Some upstream crate tarballs omit their workspace's license text. The original
texts here were retrieved from the exact commits in `.cargo_vcs_info.json`:

- `jsonschema-LICENSE`: `Stranger6667/jsonschema` commit
  `0399b89fe0145d6be90492f513d6319b44d479bf`, root `LICENSE`. Covers the
  `jsonschema-graph`, `jsonschema-regex` and `jsonschema-value` 0.66.1 crates.
- `simd-LICENSE`: `Nugine/simd` commit
  `d74c030d9dc4f3cae02146d1f497ff62726ef09a`, root `LICENSE`. Covers the
  `uuid-simd` and `vsimd` 0.8.0 crates.
- `r-efi` 7.2.0 includes its license texts and copyrights in `AUTHORS`, rather
  than a file named LICENSE. The collector preserves that file directly.

`scripts/notice-overrides.json` records the immutable source URLs. The collector
requires matching package versions, repositories, license expressions and VCS
commits before using an override. Review and update this mapping when upgrading
these dependencies. It does not retrieve license files from the network while
packaging.
