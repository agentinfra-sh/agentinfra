## Summary

<!-- Brief description of what this PR does -->

## Checklist

- [ ] Tests written — new code has unit tests, bug fixes have regression tests
- [ ] Tests pass — `make test-all` passes locally
- [ ] Clippy clean — no warnings (`cargo clippy -- -D warnings`)
- [ ] Formatted — `cargo fmt` applied
- [ ] No secrets — no API keys, tokens, or passwords in code
- [ ] Error handling — functions return `Result<T, Error>`, not `unwrap()` in library code
- [ ] Documented — public functions have doc comments, complex logic has inline comments explaining *why*
- [ ] SPEC.md updated — if the PR changes package format, API, or DB schema

## Test plan

<!-- How to verify this change works -->
