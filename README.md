# HUB UJIAN SMKN 1 MANDAU

A Rust-first static portal that organizes exam information and links for SMKN 1 Mandau.

> **Project status:** Planning / source audit  
> **Repository:** [TKJ-Team-SMKN1/Ujian-Hub](https://github.com/TKJ-Team-SMKN1/Ujian-Hub)

## Goals

- Rebuild the public-facing exam hub as a clear, mobile-first website with exactly two primary tabs.
- **Utama:** show the subject-exam hub and vocational-exam hub, with verified exam destinations where available.
- **Mapel Ujian:** show only the list of examined subjects and their schedule details; do not search for or display exam links in this tab.
- Keep application logic overwhelmingly Rust (target: 99% of authored application source).
- Avoid handwritten JavaScript.
- Use static hosting; no database, SQL, or application backend is planned.
- Preserve the destination and meaning of every verified source link.
- Treat accessibility, responsive behavior, and low-end-device performance as first-class requirements.

## Navigation

1. **Utama** — exam-link hub, separated into Mata Pelajaran and Kejuruan.
2. **Mapel Ujian** — subject list based on the verified school schedule, without exam-link discovery or link cards.

## Proposed implementation

The frontend framework and build pipeline are candidates, not locked decisions. The current direction is Rust + WebAssembly with a static output pipeline. See [Architecture](docs/ARCHITECTURE.md).

## Source of truth

The original public hub is [linktr.ee/kelasxsmkn1mandau](https://linktr.ee/kelasxsmkn1mandau). Its complete link inventory must be verified before links are implemented.

School-provided exam schedules and other documents are authoritative for their respective content. Do not infer missing dates, subjects, teacher assignments, or destination URLs.

## Project documentation

- [Source and UX audit](docs/AUDIT.md)
- [Architecture decisions](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)

## Development status

No application code has been added yet. The repository currently starts from a clean baseline.

## License

This repository is licensed under **GNU Affero General Public License v3.0 (AGPL-3.0)**. See [LICENSE](LICENSE).
