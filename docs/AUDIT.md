# Source Audit — HUB UJIAN SMKN 1 MANDAU

**Status:** Current public-page capture completed; exam destination inventory is empty at the time checked.  
**Checked:** 29 November 2026  
**Target:** https://linktr.ee/kelasxsmkn1mandau

## 1. Repository facts

- Repository: `TKJ-Team-SMKN1/Ujian-Hub`
- Visibility: public
- Default branch: `main`
- License: AGPL-3.0
- Rust/Leptos application scaffold and static build configuration are committed.

## 2. Linktree page inspection

The public Linktree page was successfully fetched through a live HTML scrape on 29 November 2026.

Observed profile content:
- Profile title: **SMK NEGERI 1 MANDAU**
- Heading: **ASESMEN SUMATIF AKHIR SEMESTER GANJIL TP. 2026/2027**
- Visible section heading: **KELAS X**
- The inspected `links-container` contains the KELAS X heading but no exam destination anchors or button records.

This is a snapshot of the public page at the time checked. It does not prove that links were never present or that the owner has no separate/private list. No destination URL can currently be copied into the new hub without additional source material.

## 3. Destination inventory

| Hub category | Verified destinations found | Status |
|---|---:|---|
| Hub Ujian Mata Pelajaran | 0 | Waiting for exact source URLs |
| Hub Ujian Kejuruan | 0 | Waiting for exact source URLs |

Do not publish guessed URLs, generic search results, or links inferred from class names. The UI must keep both categories separate and show a neutral verification-pending state until exact URLs are supplied and checked.

## 4. Schedule source

The school-provided PDF **JADWAL UJIAN SEMESTER GANJIL 2026.pdf** was read across all three pages. The document identifies the school year as 2026/2027 and is dated 28 November 2026. The exam schedule runs from 30 November through 7 December 2026, with no exam listed on 6 December.

The student-facing subject list is recorded separately in [SCHEDULE.md](SCHEDULE.md). Teacher initials and class-by-class assignments are intentionally excluded from the current Mapel Ujian tab because the requested tab is only a subject/date list.

## 5. Audit areas

- **Content integrity:** exact labels, ordering, categories, and destinations.
- **Navigation:** two clear tabs; separate general-subject and vocational hubs.
- **Mobile UX:** readable text, responsive layout, touch target size.
- **Accessibility:** semantic structure, keyboard operation, focus visibility, contrast, reduced motion, and screen-reader names.
- **Performance:** WASM transfer size, initial loading behavior, fonts, and constrained-device performance.
- **Reliability:** broken links, redirects, external destination behavior, and graceful empty states.
- **Privacy:** do not collect student identifiers, credentials, or exam responses.

## 6. Remaining evidence needed

1. Exact exam URLs for the two Utama hub categories, if these exist outside the currently visible Linktree page.
2. Confirmation from the page owner if the empty KELAS X Linktree section is intentional or temporarily incomplete.
3. Manual browser and device testing after the first successful CI build.

## 7. Audit rule

Separate facts taken from source documents from implementation recommendations. If a source does not support a detail, mark it unknown and request verification rather than silently filling the gap.


## 8. WCAG 2.2 implementation review — 29 November 2026

This is an implementation review, not a conformance claim.

| Area | Current implementation | Review status |
|---|---|---|
| 2.1.1 Keyboard (A) | View selectors are native toggle buttons with `aria-pressed`; keyboard activation is provided by the browser | Implemented; manual keyboard test pending |
| 2.4.1 Bypass Blocks (A) | Skip link targets the main landmark; main is programmatically focusable | Implemented; manual test pending |
| 2.4.3 Focus Order (A) | DOM order follows header, view selector, active panel, footer; inactive panel uses hidden | Review pending |
| 1.4.3 Contrast (AA) | Measured solid-color pairs: muted on surface 7.28:1; muted on card base 6.64:1; accent on base 10.91:1; active text on accent 9.76:1; body text on surface 13.49:1; status text on surface 11.09:1 | Base pairs exceed 4.5:1; rendered gradients and every state still need browser verification |
| 2.4.7 Focus Visible (AA) | Explicit 3px focus-visible outline; forced-colors override | Implemented; 1.4.11 contrast and manual test pending |
| 1.4.11 Non-text Contrast (AA) | Focus outline and active-state border are styled; control-state contrast not fully measured | Manual state-by-state verification pending |
| 2.4.11 Focus Not Obscured (Minimum) (AA) | No fixed overlay; main target has scroll margin | Manual viewport test pending |
| 2.5.8 Target Size (Minimum) (AA) | View selector buttons are at least 48px high; brand and skip links have larger clickable areas | Size appears above 24×24 CSS px; spacing and rendered bounds still require review |
| 1.3.1 Info and Relationships (A) | Landmarks, headings, labelled sections, list semantics, and machine-readable dates | Implemented; screen-reader review pending |
| 2.2.2 Pause, Stop, Hide (A) | No auto-updating or auto-moving content | No applicable moving content |
| 2.3.3 Animation from Interactions (AAA) | Motion is limited and reduced-motion preference is respected | Additional safeguard, not an AA requirement |

### Manual verification still required

- Keyboard-only: Tab and Shift+Tab through the page; activate both view buttons with Enter and Space; verify the active view and its pressed state remain understandable.
- Screen reader: verify the skip link, main landmark, view selector, pressed state, region labels, headings, date semantics, and subject lists.
- Zoom/reflow: 200% and 400% zoom, 320 CSS px viewport, portrait and landscape.
- Contrast: calculate text and non-text contrast for default, active, hover, focus, and status states; do not infer compliance from appearance.
- Forced colors: confirm focus and active-view states remain distinguishable.
- Mobile: touch-target spacing and page reflow on a small Android viewport.

WCAG 2.2 AA is not declared until automated and manual checks have been completed and documented.


### Semantic clarification and contrast measurements

- The two view selectors are native toggle buttons, not an ARIA Tabs Pattern implementation. They expose their state with `aria-pressed`, control the corresponding labelled region with `aria-controls`, and retain browser-native Tab/Enter/Space behavior. Arrow-key tablist navigation is therefore not claimed.
- The inactive region is removed from rendering with the native `hidden` attribute. The regions are labelled by their controlling buttons; they are not additional keyboard tab stops.
- Contrast ratios were calculated from the literal solid CSS colors using the WCAG relative-luminance formula. These are pair checks, not a complete rendered-page pass. The hub-card gradients, hover/focus/forced-color states, and non-text component boundaries still require browser-level measurement.
- The status message includes text; the amber status dot is supplementary and does not carry status by color alone.
- The `#main-content:focus` outline suppression was removed so the browser can retain its default focus indication when the skip link moves focus to the main landmark.


## 9. Updated implementation and release review — 29 November 2026

- Rust compile-time schedule checks now validate date syntax, calendar month/day ranges including leap years, weekday/date agreement, chronological ordering, non-empty subject names, and duplicate subjects within a day.
- The narrow-screen stylesheet now allows section headings and metadata to wrap and reduces decorative tab-index labels on very small screens. The skip-link destination receives an explicit visible focus outline.
- The Vercel static-hosting configuration applies baseline security headers and disables long-lived browser caching for the HTML shell. No catch-all SPA rewrite is configured, so missing assets are not rewritten to HTML.
- A Vercel Preview deployment and browser-level verification are still required. The project has not been declared WCAG 2.2 AA conformant.
- The latest previously observed GitHub Actions run failed at the formatting step; this was not a successful build. The source has since been reformatted, and the next build result must be assessed independently.


## 10. WebAssembly release metadata

The first Vercel Preview build completed, but Trunk reported that `strip = true` removed the Wasm `target_features` custom section used by wasm-bindgen for feature detection. The release profile now uses `strip = "debuginfo"` to avoid stripping that metadata. Rebuild and inspect the final Trunk output before any Production promotion.


## 11. Final Preview build review — 29 November 2026

- Vercel Preview deployment `dpl_2MZAXq5snGd36wrFzvE2qz1UhyuU` reached `READY` from commit `eda62648e554126f110ffe5395a96b39a62b3bac`.
- The optimized Rust/WASM build completed successfully in Vercel. The previous wasm-bindgen warning about a missing `target_features` custom section did not recur after changing the release profile to `strip = "debuginfo"`.
- This verifies the static build and deployment pipeline only. Browser-level checks of the protected Preview, HTTP headers, WASM MIME, asset behavior, keyboard/screen-reader interaction, 320 CSS px reflow, and forced colors remain outstanding.
- The Preview is SSO-protected and the Vercel project is not yet linked to GitHub. It is a source snapshot, not an automatic commit deployment. Production promotion has not been performed.
