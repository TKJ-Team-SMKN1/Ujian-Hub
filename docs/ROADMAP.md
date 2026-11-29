# Development Roadmap

## M0 — Source audit
- [x] Record the visible original Linktree content and its current KELAS X section.
- [ ] Verify every destination URL intended for the **Utama** tab.
- [x] Transcribe the school-provided schedule into a separate source note.
- [x] Record unknown or unavailable items without guessing.
- [x] Keep subject-list data separate from exam-link data.

## M1 — Technical proof of concept
- [x] Implement Leptos client-side rendering with Trunk.
- [x] Configure the `wasm32-unknown-unknown` target.
- [x] Keep application behavior and state in Rust; no handwritten JavaScript.
- [ ] Verify a complete clean Rust/WASM build on a deployment environment.
- [ ] Measure generated bundle size and mobile loading on representative devices.
- [x] Add a static fallback for failed CSR/WASM startup; browser verification remains pending.

## M2 — Information architecture and design
- [x] Implement exactly two primary views: **Utama** and **Mapel Ujian**.
- [x] Separate the two exam hubs: **Hub Ujian Mata Pelajaran** and **Hub Ujian Kejuruan**.
- [x] Keep **Mapel Ujian** as a subject/date list with no link search or link cards.
- [x] Implement a responsive mobile-first layout and narrow-screen wrapping.
- [x] Add visible focus, reduced-motion support, and native toggle semantics.
- [ ] Complete keyboard, screen-reader, forced-colors, and zoom/reflow review.

## M3 — Implementation
- [x] Implement the primary interface and schedule rendering in Rust/Leptos.
- [x] Add a static HTML fallback so core hub and schedule information survives a failed CSR/WASM load.
- [x] Add compile-time validation for ISO dates, real calendar dates, weekdays, ordering, and duplicate subjects per day.
- [x] Add explicit unverified-link states to both hubs.
- [ ] Add external destinations only after authoritative URLs are supplied and verified.

## M4 — Quality assurance
- [x] Record the current accessibility implementation review and known gaps.
- [x] Add baseline contrast measurements for solid color pairs.
- [ ] Verify all applicable WCAG 2.2 A/AA criteria in the rendered deployment.
- [ ] Test 320 CSS px reflow and 200% text resizing.
- [ ] Test keyboard-only operation, screen-reader output, and forced-colors mode.
- [ ] Measure performance and asset transfer on a constrained Android device.

## M5 — Deployment
- [x] Set Vercel as the sole hosting target; remove Netlify configuration.
- [x] Add Vercel response-header configuration and deployment documentation.
- [x] Disable automatic Vercel Git deployments during active development.
- [x] Create a Vercel Preview deployment; the Rust/WASM release build completed successfully.
- [ ] Verify deployed WASM MIME, asset 404 behavior, cache headers, and browser loading (Preview is protected by Vercel SSO, so this requires an authenticated browser session).
- [ ] Promote to Production after Preview and content verification.

## Deployment freeze

Automatic Git-triggered deployments are disabled globally through `git.deploymentEnabled: false` in the root `vercel.json`. This is a hosting-side deployment control only; GitHub Actions CI continues to run on pushes and pull requests. Do not run manual, CLI, API, or dashboard deployments until explicitly authorized. The existing Preview is a historical snapshot and must not be treated as a live build of current `main`.

## Working rule

CI is one source of evidence, not the sole release authority. Continue code review, source validation, accessibility review, and deployment preparation independently when CI is delayed or failing. Never mark a check as passed without evidence.
