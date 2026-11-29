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
