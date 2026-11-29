# Vercel Deployment

## Current production release

<badge>Production — READY</badge>

- **Project:** `ujian-hub-smkn1-mandau`
- **Production alias:** https://ujian-hub-smkn1-mandau.vercel.app
- **Additional project alias:** https://ujian-hub-smkn1-mandau-hypergarudas-projects.vercel.app
- **Deployment ID:** `dpl_4WQM8T7jQf43UQcZJxv7gxvdRXbR`
- **Deployment state:** `READY`
- **Target:** `production`
- **Source branch:** `main`
- **Source commit:** `a9279af0e26928ee9168d4fdd129a07e20281531`
- **Commit message:** `Isolate static fallback for safe client mount`

This record was checked against Vercel deployment metadata on 29 November 2026. The READY state confirms that Vercel completed the production deployment and assigned the listed aliases. It does not replace browser-level accessibility or content verification.

## Deployment controls

The root `vercel.json` sets `git.deploymentEnabled` to `false`, disabling automatic Git-triggered deployments for all branches. This does not disable GitHub Actions CI and does not prevent manual, CLI, API, or dashboard deployments.

The production release above was explicitly initiated. Future releases must also be explicitly authorized; do not assume a Git push will deploy.

Official reference: [Vercel Git Configuration — Turning off all automatic deployments](https://vercel.com/docs/project-configuration/git-configuration#turning-off-all-automatic-deployments).

## Hosting model

Ujian-Hub is a static Leptos CSR application. Trunk compiles Rust to WebAssembly and emits the deployable site in `dist/`. Vercel serves those static files; no Vercel Functions, API routes, database, or server runtime are required.

## Build configuration

- Framework preset: Other / no framework preset
- Root directory: repository root
- Build command: `trunk build --release`
- Output directory: `dist`
- WebAssembly target: `wasm32-unknown-unknown`
- Trunk: pinned to `0.22.2` and installed by `scripts/install-trunk.sh` with SHA-256 verification

## Routing and response headers

The app uses client-side state for its two views. Do not add a catch-all rewrite that serves `index.html` for missing assets: missing JavaScript or WebAssembly must return a real 404, not HTML with a misleading success status.

`vercel.json` adds baseline security headers and asks browsers to revalidate the HTML shell. Hashed Trunk assets can be cached by content hash; confirm emitted filenames and response headers before adding immutable cache rules.

No Content Security Policy is set until the generated Trunk bootstrap and WebAssembly loading behavior have been inspected on the deployed output. Do not add broad `unsafe-eval` as a shortcut.

## Release verification

Before each future Production promotion:

1. Build from the exact Git commit with stable Rust and Trunk.
2. Verify the Preview output and asset paths.
3. Inspect HTTP status, HTML, JavaScript, WebAssembly MIME type, security headers, cache behavior, and asset 404 behavior.
4. Verify both views, direct refresh, keyboard operation, screen-reader labels, 320 CSS px reflow, 200% text resize, and forced-colors behavior.
5. Confirm school content and destination URLs against authoritative sources.
6. Promote to Production only after the checks and content review are complete.

CI status is evidence, not the sole release authority. Never describe an accessibility check as passed without its actual result.

## Git integration

Automatic Git deployments are disabled by configuration. The production deployment is associated with the `main` branch and the source commit listed above. Keep the explicit deployment control in place until the project owner chooses to enable automatic releases.
