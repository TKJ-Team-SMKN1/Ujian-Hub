# Development Roadmap

## M0 — Source audit
- [ ] Capture the complete original Linktree content.
- [ ] Verify every destination URL.
- [ ] Review the school-provided schedule PDF and notices.
- [ ] Record unknown or expired items without guessing.

## M1 — Technical proof of concept
- [ ] Test Leptos with a static deployment pipeline.
- [ ] Verify Rust/WASM build on CI.
- [ ] Confirm no handwritten JavaScript.
- [ ] Measure bundle size and mobile loading.
- [ ] Record framework/build decisions.

## M2 — Information architecture and design
- [ ] Define navigation from verified source categories.
- [ ] Create responsive mobile-first layout.
- [ ] Define accessible color, typography, focus, and motion tokens.
- [ ] Review with keyboard and screen-reader workflows.

## M3 — Implementation
- [ ] Build reusable Rust UI components.
- [ ] Add verified schedule and resource data.
- [ ] Add clear external-link behavior.
- [ ] Add empty, unavailable, and error states.

## M4 — Quality assurance
- [ ] Validate all links.
- [ ] Test responsive breakpoints.
- [ ] Test keyboard-only navigation.
- [ ] Run accessibility checks and manual review.
- [ ] Test current Chrome/Firefox mobile and desktop.
- [ ] Measure performance on constrained hardware.

## M5 — Deployment
- [ ] Configure static hosting.
- [ ] Validate preview deployment.
- [ ] Verify production URLs and redirects.
- [ ] Publish release notes and source attribution.

## Working rule

Do not mark a milestone complete without evidence (commit, test output, source inventory, or deployment URL).
