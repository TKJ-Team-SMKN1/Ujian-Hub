# Source Audit — HUB UJIAN SMKN 1 MANDAU

**Status:** Partial; source inventory blocked pending verifiable page access.  
**Target:** https://linktr.ee/kelasxsmkn1mandau

## 1. Verified repository facts

- Repository: `TKJ-Team-SMKN1/Ujian-Hub`
- Visibility: public
- Default branch: `main`
- License present: AGPL-3.0
- Initial repository contents: `LICENSE`

## 2. Source access

An automated fetch of the Linktree URL returned HTTP 403 on 2026-11-29. This does not establish that the page is unavailable to ordinary visitors; it only means the current fetch method could not inspect it.

A prior public-page preview exposed the profile identity and an exam/assessment heading, but did not expose a complete set of destination URLs. Therefore, the inventory below remains **unverified/incomplete**.

## 3. Required content inventory

For every source item, record:

| Field | Required evidence |
|---|---|
| Display title | Exact visible title |
| Destination URL | Exact target URL, checked by opening it |
| Category | Class / subject / announcement / document, only when supported |
| Audience | Class or group explicitly stated by source |
| Availability | Current, expired, or unknown after checking destination |
| Source evidence | Screenshot, source page, or supplied official document |
| Last checked | Date of verification |

Do not create replacement URLs or guess destinations from button labels.

## 4. Audit areas

- **Content integrity:** exact labels, ordering, categories, and destinations.
- **Navigation:** number of steps to reach a resource; clear return path.
- **Mobile UX:** readable text, touch target size, responsive layout.
- **Accessibility:** semantic structure, keyboard operation, focus visibility, contrast, reduced motion, and screen-reader names.
- **Performance:** initial transfer size, WASM loading, font strategy, and behavior on constrained devices.
- **Reliability:** broken links, redirects, external destination behavior, and graceful errors.
- **Privacy:** avoid collecting student identifiers or exam responses; this portal is a navigation hub, not an exam platform.

## 5. Evidence still needed

1. Complete list of Linktree buttons and exact URLs. A full-page screenshot plus copied link URLs is acceptable.
2. School-provided schedule PDF and any supporting notices in their original form.
3. Confirmation of which items are still active for the intended exam period.

## 6. Audit rule

Separate facts taken from source documents from implementation recommendations. If a source does not support a detail, mark it unknown and request verification rather than silently filling the gap.
