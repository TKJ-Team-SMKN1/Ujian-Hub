# HUB UJIAN SMKN 1 MANDAU

A Rust-first static portal for exam navigation and schedule information at SMK Negeri 1 Mandau.

> **Project status:** Active development. Automatic Vercel Git deployments are disabled in `vercel.json`; no deployment is being performed. The existing protected Preview is a historical source snapshot and does not represent the latest `main` branch.  
> **Repository:** [TKJ-Team-SMKN1/Ujian-Hub](https://github.com/TKJ-Team-SMKN1/Ujian-Hub)

## Product structure

The website has exactly two primary tabs:

1. **Utama** — two distinct hubs:
   - Hub Ujian Mata Pelajaran
   - Hub Ujian Kejuruan

   Only exact destinations verified from an authoritative source may be published. The current public Linktree page was inspected on 29 November 2026; its visible profile content contains the heading **KELAS X** but no exam destination buttons. The two hub sections therefore show a verification-pending state instead of fabricated links.

2. **Mapel Ujian** — the subject list and dates from the school-provided Ujian Semester Ganjil 2026/2027 schedule. This tab is informational only: it has no exam-link search, scraping, or link cards.

## Technical direction

- Rust + Leptos client-side rendering.
- WebAssembly target: `wasm32-unknown-unknown`.
- Trunk for development and static production builds.
- Static output in `dist/`; no database, SQL, or application backend.
- No handwritten JavaScript. The framework/toolchain-generated JavaScript loader is disclosed as generated runtime output.
- Responsive dark UI with visible focus and reduced-motion handling.

## Local development

Install Rust stable, the WASM target, and Trunk:

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
trunk serve
```

Build the static site:

```sh
trunk build --release
```

The output in `dist/` can be deployed to a static host. Vercel response headers are configured in `vercel.json`; build and deployment settings are documented in [Vercel deployment notes](docs/DEPLOYMENT.md).

## Source of truth

- Original hub: [linktr.ee/kelasxsmkn1mandau](https://linktr.ee/kelasxsmkn1mandau)
- Exam schedule: school-provided **JADWAL UJIAN SEMESTER GANJIL 2026.pdf** (issued 28 November 2026)

Do not infer missing subjects, dates, class assignments, or destination URLs. See [Schedule source notes](docs/SCHEDULE.md).

## Project documentation

- [Source and UX audit](docs/AUDIT.md)
- [Architecture decisions](docs/ARCHITECTURE.md)
- [Schedule source notes](docs/SCHEDULE.md)
- [Roadmap](docs/ROADMAP.md)
- [Accessibility and learning-interface research](docs/RESEARCH.md)
- [Vercel deployment notes](docs/DEPLOYMENT.md)

## License

GNU Affero General Public License v3.0 (AGPL-3.0). See [LICENSE](LICENSE).
