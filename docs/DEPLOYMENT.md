# Vercel Deployment

## Development deployment freeze

As of 29 November 2026, the root `vercel.json` sets `git.deploymentEnabled` to `false`, disabling automatic Git-triggered deployments for all branches. This does not disable GitHub Actions CI and does not itself prevent manual, CLI, API, or dashboard deployments. No deployment is authorized during this development phase. The previously recorded Preview is a historical source snapshot; it does not automatically update with current Git commits.

Official reference: [Vercel Git Configuration — Turning off all automatic deployments](https://vercel.com/docs/project-configuration/git-configuration#turning-off-all-automatic-deployments).

## Hosting model

Ujian-Hub is a static Leptos CSR application. Trunk compiles Rust to WebAssembly and emits the deployable site in `dist/`. Vercel serves those static files; no Vercel Functions, API routes, database, or server runtime are required.

## Project settings

- Framework preset: Other / no framework preset
- Root directory: repository root
- Install command: `. /rust/env && rustup target add wasm32-unknown-unknown && sh scripts/install-trunk.sh`
- Build command: `. /rust/env && trunk build --release`
- Output directory: `dist`
- Git connection: not linked yet; this first Preview is uploaded as a source snapshot from the GitHub repository.
- Production branch: not configured until the repository is connected.

The Rust install step is required because Vercel's generic static hosting does not itself compile Rust. The Vercel build image exposes its Rust environment through `/rust/env`; source it before invoking Rust tools. Trunk is pinned to `0.22.2` and downloaded from the official release with SHA-256 verification by `scripts/install-trunk.sh`, so CI and Vercel use the same builder binary.

## Routing and response headers

The app currently has one document route and uses client-side state for the two views. Do not add a catch-all rewrite that serves `index.html` for missing assets: missing JavaScript or WebAssembly must return a real 404, not HTML with a misleading success status.

`vercel.json` adds baseline security headers and asks browsers to revalidate the HTML shell. Hashed Trunk assets can be cached by content hash; confirm the emitted filenames and response headers on a preview before adding immutable cache rules.

No Content Security Policy is set until the generated Trunk bootstrap and WebAssembly loading behavior have been inspected on the deployed output. Do not add broad `unsafe-eval` as a shortcut.

## Release sequence

1. Build from the exact Git commit with stable Rust and Trunk.
2. Create a Vercel Preview deployment.
3. Inspect HTTP status, HTML, JavaScript, WebAssembly MIME type, security headers, cache behavior, and asset 404 behavior.
4. Verify both views, direct refresh, keyboard operation, screen-reader labels, 320 CSS px reflow, 200% text resize, and forced-colors behavior.
5. Promote to Production only after the preview checks and school content review are complete.

CI status is evidence, not the sole release authority. A failed or unavailable CI run must be diagnosed, but development and manual verification can continue independently. Never describe a build or accessibility check as passed without its actual result.

## Git integration status

The Vercel project is currently not linked to GitHub. The initial Preview deployment is a source-file snapshot tied to the recorded repository commit. This avoids an automatic Production deployment while the first build and browser checks are pending. Once Preview is accepted, connect the GitHub repository in Vercel and set `main` as the production branch to enable normal commit-driven deployments.


## Current Preview deployment

- Project: `ujian-hub-smkn1-mandau`
- Deployment: `dpl_2MZAXq5snGd36wrFzvE2qz1UhyuU`
- State: `READY` (Preview)
- URL: https://ujian-hub-smkn1-mandau-eh95mda7f-hypergarudas-projects.vercel.app
- Source commit: `eda62648e554126f110ffe5395a96b39a62b3bac`
- The team has SSO protection enabled for Preview deployments. The project is not connected to GitHub; this deployment was uploaded as a source snapshot.
- No Production deployment or custom domain has been created.
