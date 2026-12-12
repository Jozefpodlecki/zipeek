# Shell checks

Theme, sidebar, footer, and shell behaviour coverage. Part of the
[testing index](../acceptance/testing.md). Approved requirements in
[D24](../../project-management/decisions/web-and-ui.md#d24-web-shell-and-landing-direction),
[D25](../../project-management/decisions/web-and-ui.md#d25-compact-collapsible-shell), and
[D26](../../project-management/decisions/web-and-ui.md#d26-persistent-landscape-and-loading-presentation).

## Landing desktop download coverage

The portable predicate in `zipeek-application/src/onboarding.rs` has table-driven cases for the official HTTPS location, path boundaries, default/non-default ports, unrelated hosts, local deployments, empty location fields and desktop exclusion. The Web adapter additionally hides the section if a location read fails. The browser adapter reads location fields separately, so query strings and fragments do not participate in eligibility. There are no frontend unit tests in `zipeek-web`.

`crates/zipeek-e2e/tests/onboarding_download.rs` uses the existing managed harness and real first-visit landing page. Local root and local Pages scenarios assert DOM absence. The focused positive scenario uses `SuiteKind::OfficialPages`, a second loopback HTTPS fixture serving the same local Pages build, an ephemeral OpenSSL certificate, a Chrome-only hostname/port mapping and a certificate public-key pin scoped to that browser. No system DNS or certificate trust settings are changed. The test first checks a fixture-only endpoint and secure context before navigating to the application. Its assertions cover the actual HTTPS origin, visible semantic anchor, release destination, external-link attributes, keyboard navigation, absence upon entering onboarding, normal onboarding completion and absence outside landing. It does not follow the release link. Normal root and Pages harness startup remain HTTP.

The official-origin scenario is opt-in because it requires Chrome and OpenSSL with `req -addext` support (1.1.1 or later) in addition to the ordinary E2E prerequisites. The following are **future execution commands**, not completed checks:

```powershell
cargo test --locked -p zipeek-application onboarding::tests::desktop_download_requires_official_pages_location -- --exact
cargo test --release --locked -p zipeek-e2e --test onboarding_download onboarding_download_hidden_on_local_deployments -- --exact --nocapture
cargo test --release --locked -p zipeek-e2e --test onboarding_download -- --ignored --exact onboarding_download_link_visible_on_official_pages --nocapture
```

Run compile-only checks first: `cargo check --locked -p zipeek-application --all-targets`, `cargo check --locked --target wasm32-unknown-unknown -p zipeek-web` and `cargo check --locked -p zipeek-e2e --test onboarding_download`. The source checkpoint is WIP: no Rust compilation, fixture startup, browser execution or test results are claimed.

## Theme, sidebar, and footer coverage

- With no saved selection, verify dark is the default even if the OS prefers light.
  Toggle to light and back to dark, reload, and navigate routes to verify
  persistence. A saved light choice must override the preferred dark default.
- Check the same theme during static HTML loading, Yew loading, and ready content;
  theme initialization must avoid a light flash during the startup handoff.
- Verify the shared left sidebar has the theme toggle and a bottom-anchored GitHub
  icon whose link is `https://github.com/Jozefpodlecki/zipeek`, with an accessible
  name.
- Verify the footer shows Jozef Podlecki, the copyright symbol and current year,
  and the required CC-CEDICT attribution when dictionary data is served.

## Compact shell coverage (D25 / A28)

- Verify actual document dimensions at 1024x768, 1280x720, 1366x768: no
  unintended vertical overflow.
- Verify top-right theme placement; removed decorative copy; drawer visibility
  and state; keyboard collapse and re-expansion; `aria-expanded`; hidden
  navigation when collapsed; full-width main content when collapsed; mobile
  collapse/navigation.
- Verify long mobile content remains scrollable rather than being clipped or
  hidden.
- Verify theme containment is measured against actual top-panel bounds
  (`--topbar-height`), not a hardcoded pixel count.

## Landscape and loading coverage (D26 / A30)

- Block the real wasm resource via CDP to inspect the actual bootstrap DOM, not
  injected preview markup.
- Verify the loading panel is centered and unclipped at 1280x800 and 360x800.
- Verify the original image is decoded and outside `#root`, in both saved themes.
- Verify no vertical overflow on the bootstrap viewport.
- Verify reduced-motion emulation disables spinner animation.
- After unblocking and reloading, verify the live app keeps the same backdrop
  when toggling theme, and that the route `Loader` exposes the same Loading status.

## A27 / A28 / A29 / A30 evidence

A27 added two Chrome tests: landing shell/theme (copyright/attribution, dark
default, keyboard switch, persisted light after reload, malformed saved
preference recovery, continued UI switching when storage writes throw) and
responsive navigation (three real tiles, repository URL, active route, brand
Home, skip-to-content without hash change). Typed CDP viewport emulation checks
360, 768, 1024, 1280 px widths with no horizontal overflow. Screenshots under
`target/a27-*`.

A28 added one Chrome test for actual document dimensions at 1024x768, 1280x720,
1366x768; top-right theme placement; drawer visibility/state/keyboard
interaction; mobile navigation/scrolling. Screenshots under `target/a28-*`.

A29 reuses the same Chrome tests to check refined shell: 48px top panel via
shared `--topbar-height`; containment measured against actual panel bounds;
arrow-free cards; borderless theme control with hover/focus-visible feedback.

A30 added one Chrome test for landscape and loading: CDP-blocked wasm to inspect
bootstrap DOM; centered loading panel at 1280x800 and 360x800; decoded image
outside `#root`; both themes; no bootstrap overflow; reduced-motion spinner
disabled; live-app backdrop retained across theme toggle; route `Loader` shares
accessible Loading status. Screenshots under `target/a30-*`.

Workspace test counts by task: A27 = 55 domain + 2 Chrome; A28 = 55 + 3 Chrome;
A29 = 55 + 3 Chrome; A30 = 55 + 4 Chrome. All five gates pass for each task.
Logs: `target/a27-final-workspace-tests.log`, `target/a28-workspace-tests.log`,
`target/a29-workspace-tests.log`, `target/a30-workspace-tests.log`.

## Current status

D24/D25/D26 are implemented (A27/A28/A29/A30). All shell behaviour covered above
passes in Chrome. Database-backed content (DailyWordCard, Browse, practice
exercises) is not tested by these shell tests - see [browser-db.md](browser-db.md)
and the per-feature coverage files. Theme bootstrapping during startup is covered
above and by [startup.md](startup.md); they overlap intentionally because the
failure modes differ (blank frame vs. wrong colour flash).

## A22 target acceptance - not yet implemented

The baseline evidence above describes the existing shell. Later A35/feature
coverage must replace decorative-navigation/drawer-repository expectations with
label-only links and aria-current="page", plus the preserved external repository
link in the dot-separated footer row. Assert the agreed copy in UX,
including neutral sentence case, HSK 7-9 and Listen, as surfaces are implemented.

Cover keyboard operation of every control, visible focus, committed route focus
to main/heading, route-specific document.title and an escapable mobile drawer.
Correct/wrong states include ✓/✗, not colour alone. Manually spot-check text
contrast ≥4.5:1 and component/focus/icon contrast ≥3:1 in both themes. Include
muted traditional hanzi, dimmed answers, footer, theme button and feedback.
Do not add an automated accessibility dependency or claim WCAG conformance.

Target viewport widths are 400/640/768/1024/1280/1920px: no horizontal overflow
at 400, desktop rail and two match columns at 768+, Browse cards below 1280 and
table at 1280+, full-width content and readable future summary at 1920. Below
768, match columns stack in separate visual containers. Check both orientations,
pointer/touch/keyboard and natural scrolling as features land. One-line footer
fit at 400px is an explicit implementation review item. These checks do not
replace historical evidence or claim the target CSS already exists.


## A35 current shell acceptance - 2026-10-28

A35 implements the answered shell styling/cleanup requirements above. Navigation
is label-only with aria-current and no active visual decoration; the preserved
repository link is now icon-only in the footer. The user approved attribution
wrapping inside its item while keeping copyright, separators and icon in a single
horizontal row. No horizontal overflow appears at 400px; the top panel and main
fill available width, including ultrawide screens.

The shared root/Pages styling scenario checks dark/light at 400/640/768/1024/1280/
1920px, md rail and lg three-tile boundaries, uncapped main, focus outline/offset,
resting borderless theme control, footer link attributes/touch target, backdrop
ownership and reduced-motion hover. Bootstrap and mounted Loading/Failed/Ready+
Retry remain covered. Screenshot/metric comparisons preserve card geometry,
typography, gradient and blur outside deliberate breakpoint/width changes.

The minimum muted-text contrast bound on surface/card layers is about 5.39:1
(dark) and 5.43:1 (light). Focus/accent against surface is about 8.75:1 and 5.50:1.
These use conservative black/white backing composition, not a full rendered-pixel
or WCAG audit. Future exercise feedback and daily word field contrast still need
checks when those features exist. See [evidence](review-workflow.md).
