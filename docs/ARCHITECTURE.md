# Architecture Proposal

**Status:** Proposed; validate framework and build output before implementation.

## 1. Product boundary

HUB UJIAN SMKN 1 MANDAU is a static information and navigation website. It is not an examination engine, student information system, or grade-management application.

Out of scope unless explicitly approved later:
- database and SQL;
- user accounts and authentication;
- exam question delivery or answer collection;
- server-side application logic;
- collection of student personal data.

## 2. Rust-first target

Target: at least 99% Rust among authored application logic/source files, measured and documented using a declared counting method. HTML, CSS, SVG, configuration, and generated build artifacts are excluded from the Rust source numerator and denominator.

Policy:
- no handwritten JavaScript;
- Rust owns application behavior and interactive UI logic;
- browser-native HTML and CSS remain permitted;
- generated JavaScript or framework runtime output must be disclosed rather than misrepresented as authored Rust;
- third-party scripts are not allowed by default.

## 3. Candidate stack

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

## 4. Static delivery model

Expected deployment artifacts:
- HTML entry document;
- CSS;
- WebAssembly binary and its loader/runtime assets;
- local fonts and images;
- static, source-verified content data.

No application server or database is required for the planned scope.

## 5. Content model

Keep source content separate from presentation. Each link record should contain:
- stable internal identifier;
- exact display label;
- exact verified destination URL;
- source/category metadata only where evidenced;
- optional audience and availability status only when verified;
- source reference and last-verified date.

Do not store credentials, student IDs, exam answers, or private student data.

## 6. Quality requirements

- WCAG 2.2 AA target, tested rather than self-declared.
- Keyboard-accessible navigation and visible focus.
- Responsive layout, including narrow mobile viewports.
- Reduced-motion support.
- Local asset strategy where practical.
- External links clearly identified.
- Broken-link and build checks in CI.
- Measure actual WASM and total transfer size; do not claim performance from language choice alone.

## 7. Decision gates

Before locking the stack:
1. Build a minimal Leptos static prototype.
2. Confirm it deploys as static files without a server.
3. Confirm no handwritten JavaScript is needed for the chosen interactions.
4. Measure output size and loading behavior on a low-end mobile device.
5. Document any framework-generated JavaScript/runtime requirement.
