# Architecture Proposal

**Status:** Proposed; validate framework and build output before implementation.

## 1. Product boundary

HUB UJIAN SMKN 1 MANDAU is a static information and navigation website. It is not an examination engine, student information system, or grade-management application.

Out of scope unless explicitly approved later:
- database and SQL;
- user accounts and authentication;
- exam question delivery or answer collection;
- server-side application logic;
- collection of student personal data;
- discovering or scraping exam destinations for the subject-list tab.

## 2. Primary navigation: exactly two tabs

### Tab 1 — Utama

Purpose: the central exam hub.

Content sections:
- **Hub Ujian Mata Pelajaran** — cards or grouped entries for verified subject-exam destinations.
- **Hub Ujian Kejuruan** — cards or grouped entries for verified vocational-exam destinations.
- Grouping by class or program may be used only when supported by the source material.

This tab may contain exam links, but only exact destinations that have been supplied or verified. Do not fabricate placeholder URLs.

### Tab 2 — Mapel Ujian

Purpose: a readable list of subjects included in the exam schedule.

Content:
- subject name;
- exam date;
- optional session/order details only when explicitly present in the official schedule.

This tab is informational only. It must not search for exam links, scrape destinations, or display exam-link cards. Its data comes from the school-provided schedule document.

## 3. Rust-first target

Target: at least 99% Rust among authored application logic/source files, measured and documented using a declared counting method. HTML, CSS, SVG, configuration, and generated build artifacts are excluded from the Rust source numerator and denominator.

Policy:
- no handwritten JavaScript;
- Rust owns application behavior and interactive UI logic;
- browser-native HTML and CSS remain permitted;
- generated JavaScript or framework runtime output must be disclosed rather than misrepresented as authored Rust;
- third-party scripts are not allowed by default.

## 4. Candidate stack

| Layer | Candidate | Notes |
|---|---|---|
| UI and application logic | Leptos | Evaluate client-side rendering and static hosting compatibility |
| Language | Rust stable | Pin toolchain after CI validation |
| Browser target | `wasm32-unknown-unknown` | WebAssembly output |
| Build | Trunk | Candidate build/dev tool |
| Styling | Plain CSS | No runtime CSS framework required |
| Icons | Local SVG | Avoid unnecessary external requests |
| Hosting | Static hosting | Netlify or Cloudflare Pages can be evaluated |

This is a proposal, not a claim that the framework/build pipeline has already been tested.

## 5. Static delivery model

Expected deployment artifacts:
- HTML entry document;
- CSS;
- WebAssembly binary and its loader/runtime assets;
- local fonts and images;
- static, source-verified content data.

No application server or database is required for the planned scope.

## 6. Content model

Keep source content separate from presentation.

Exam hub link record:
- stable internal identifier;
- exact display label;
- exact verified destination URL;
- hub category: subject or vocational;
- class/program metadata only where evidenced;
- source reference and last-verified date.

Subject schedule record:
- stable internal identifier;
- exact subject name as written in the official schedule;
- exam date;
- other schedule fields only when present in the source document.

Do not store credentials, student IDs, exam answers, or private student data. Do not add a destination URL to a subject schedule record.

## 7. Quality requirements

- WCAG 2.2 AA target, tested rather than self-declared.
- Keyboard-accessible tab navigation and visible focus.
- Responsive layout, including narrow mobile viewports.
- Reduced-motion support.
- Local asset strategy where practical.
- External links clearly identified in the Utama tab.
- Broken-link and build checks in CI.
- Measure actual WASM and total transfer size; do not claim performance from language choice alone.

## 8. Decision gates

Before locking the stack:
1. Build a minimal Leptos static prototype.
2. Confirm it deploys as static files without a server.
3. Confirm no handwritten JavaScript is needed for the chosen interactions.
4. Measure output size and loading behavior on a low-end mobile device.
5. Document any framework-generated JavaScript/runtime requirement.
