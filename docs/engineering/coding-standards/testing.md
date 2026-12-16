# Testing coding standards

## Tests

- Unit tests in the same file as the code (`#[cfg(test)] mod tests { ... }`)
  for pure logic.
- Integration tests in `tests/` for cross-module behaviour.
- Test names describe the scenario, not the function:
  - Bad: `test_build_round`
  - Good: `build_round_returns_insufficient_pool_when_strict_view_is_small`
- Fixtures live in `tests/fixtures/` as data, not inline structs, when larger
  than ~20 lines. See TESTING.md's fixture patterns.
- Golden tests (round builder, seed encoding) assert both the input string and
  the expected output hash - see ROUND_GENERATION.md for the contract.


## E2E component selectors

- Give significant mounted Yew page and feature roots a unique, stable
  `data-component="kebab-case-name"` value. Prefer identifying the component
  (for example, `browse-page`) rather than its current heading or CSS layout.
- Use `data-action` for controls where action identity improves testing, and
  `data-state` or an existing dedicated `data-*` attribute for observable state.
  Retain semantic roles, accessible labels, and native keyboard behaviour.
- E2E selectors must not infer a route from an incidental tag structure or
  placeholder once the route renders a real component. Placeholders may still
  be asserted for genuine unimplemented or not-found routes.
- Preserve existing test-specific attributes during gradual migration; no
  dependency or round-URL format changes are required.

