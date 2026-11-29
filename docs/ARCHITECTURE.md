# Architecture Decision — HUB UJIAN SMKN 1 MANDAU

**Status:** Leptos CSR + Trunk selected for the first implementation; CI and device validation remain open.

## 1. Product boundary

HUB UJIAN is a static information and navigation website. It is not an examination engine, student information system, or grade-management application.

Out of scope:
- database and SQL;
- user accounts and authentication;
- exam question delivery or answer collection;
- server-side application logic;
- collection of student personal data;
- discovering or scraping exam destinations for the Mapel Ujian tab.

## 2. Primary navigation: exactly two tabs

### Tab 1 — Utama

Contains two separate hub categories:
- **Hub Ujian Mata Pelajaran**
- **Hub Ujian Kejuruan**

Only exact destination URLs supplied or verified from an authoritative source may become active links. Until then, show a neutral pending-verification state. Never fabricate a link.

### Tab 2 — Mapel Ujian

Contains the schedule-based subject list:
- exact subject name;
- exam date;
- optional session details only if explicitly requested and present in the source.

This tab is informational only. It does not search for exam links, scrape destinations, or render exam-link cards. Schedule data is kept separate from destination data.

## 3. Selected stack

| Layer | Selection |
|---|---|
| UI and application logic | Leptos 0.8 CSR |
| Language | Rust stable |
| Browser target | `wasm32-unknown-unknown` |
| Build/dev server | Trunk |
| Styling | Plain local CSS |
| Hosting | Static hosting; Vercel only (automatic Git deployments disabled during development) |
| Data | Compile-time/static data; no runtime database |

The official Leptos guide documents CSR with Trunk and a release build that produces static files in `dist/`: https://book.leptos.dev/deployment/csr.html

## 4. Rust percentage policy

Target: at least 99% Rust among authored application logic/source files, measured and documented with a declared counting method.

- Rust owns application behavior and interactive UI logic.
- No handwritten JavaScript.
- HTML, CSS, SVG, and configuration are permitted and excluded from the application-logic numerator/denominator.
- Leptos/Trunk-generated JavaScript glue and runtime files must be disclosed; they are not authored application logic.
- Do not describe the browser delivery bundle as 100% Rust.

## 5. Static delivery model

`trunk build --release` creates the deployable `dist/` directory. The host serves static files; there is no application server or database.

CSR trade-off: the browser must load the generated JavaScript loader and WASM module before Leptos can provide the interactive view. The HTML shell therefore includes a static fallback with both hub categories and the full subject/date schedule. Rust mounts into `#app-root` and clears that fallback only after the WASM entrypoint executes. If JS/WASM fails, the basic information remains available. This does not make the tabs interactive without WASM, but it avoids an empty page.

## 6. Content model

Exam hub link record:
- stable internal identifier;
- exact display label;
- exact verified destination URL;
- category: subject or vocational;
- class/program metadata only where evidenced;
- source reference and last-verified date.

Subject schedule record:
- stable internal identifier;
- exact subject name;
- exam date;
- optional schedule fields only when present in the official document.

Do not add destination URLs to subject schedule records. Do not store credentials, student IDs, or exam answers.

## 7. Quality requirements

- WCAG 2.2 AA target, tested rather than self-declared.
- Keyboard-accessible navigation and visible focus.
- Responsive mobile-first layout.
- Reduced-motion support.
- Local assets where practical.
- Verify all external links before release.
- Measure actual WASM and total transfer size.
- CI formatting and release build checks.

## 8. Decision gates

1. CI confirms formatting and a release WASM build.
2. Inspect generated `dist/` artifacts and actual transfer size.
3. Test the two tabs with keyboard and screen reader.
4. Test mobile layout and load behavior on constrained hardware.
5. Add only source-verified exam destinations.
6. Deploy a preview before production.


## Static hosting target — Vercel

The application is a Rust/Leptos CSR bundle compiled by Trunk. Vercel serves the generated `dist/` directory as static assets; there is no application server, API, or database. The deployment configuration and release checks are documented in [DEPLOYMENT.md](DEPLOYMENT.md). No handwritten JavaScript is part of the application source; Trunk's generated loader glue is build output.
