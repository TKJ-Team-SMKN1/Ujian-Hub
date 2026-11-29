# Development Roadmap

## M0 — Source audit
- [ ] Capture the complete original Linktree content.
- [ ] Verify every destination URL intended for the **Utama** tab.
- [ ] Review the school-provided schedule PDF and notices for the **Mapel Ujian** tab.
- [ ] Record unknown or expired items without guessing.
- [ ] Keep subject-list data separate from exam-link data.

## M1 — Technical proof of concept
- [ ] Test Leptos with a static deployment pipeline.
- [ ] Verify Rust/WASM build on CI.
- [ ] Confirm no handwritten JavaScript.
- [ ] Measure bundle size and mobile loading.
- [ ] Record framework/build decisions.

## M2 — Information architecture and design
- [ ] Implement exactly two primary tabs: **Utama** and **Mapel Ujian**.
- [ ] Design Utama with two sections: **Hub Ujian Mata Pelajaran** and **Hub Ujian Kejuruan**.
- [ ] Design Mapel Ujian as a schedule-based subject list only, with no exam-link search or link cards.
- [ ] Create responsive mobile-first layout.
- [ ] Define accessible color, typography, focus, and motion tokens.
- [ ] Review with keyboard and screen-reader workflows.

## M3 — Implementation
- [ ] Build reusable Rust UI components.
- [ ] Add verified exam destinations only to the Utama tab.
- [ ] Add verified subject and schedule data to the Mapel Ujian tab.
- [ ] Add clear external-link behavior in Utama.
- [ ] Add empty, unavailable, and error states.

## M4 — Quality assurance
- [ ] Validate all links shown in Utama.
- [ ] Confirm Mapel Ujian contains no exam-link lookup or link cards.
- [ ] Test responsive breakpoints.
- [ ] Test keyboard-only navigation and tab semantics.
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
