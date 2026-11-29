# Accessibility and Learning-Interface Research Notes

**Scope:** Design evidence for a small static exam-information portal. This is not clinical guidance and does not infer any learner's diagnosis or needs.

## Standards baseline

- WCAG 2.2 is the normative accessibility baseline. The project targets applicable Level A and AA success criteria; conformance is not claimed until the complete product is tested.
- The two view selectors are native toggle buttons with `aria-pressed`, `aria-controls`, and labelled content regions. They are intentionally not presented as ARIA tabs, so arrow-key tablist behavior is not claimed.
- Test 320 CSS px reflow (including the equivalent 400% zoom scenario from a 1280 CSS px viewport), 200% text resizing, visible and unobscured focus, keyboard access, non-text contrast, and touch target spacing.

## Literature signals

1. **Mbaye et al. (2026), “Cognitive Accessibility of Digital Learning Resources: A Critical Comparison of Cognitive, Pedagogical and Technical Approaches.”** The paper proposes a multi-dimensional framework spanning access/orientation, extraneous cognitive load, meaning construction, and self-regulation. Treat it as a proposed framework; the authors note the need for empirical validation. DOI: https://doi.org/10.30574/wjarr.2026.32.2.2865
2. **Sharmin (2025), “Cognitive Effort Analysis in Digital Learning Environments.”** Relevant to considering cognitive effort in digital learning, but the portal itself is an information directory, not an instructional intervention.
3. **Faudzi et al. (2022), “The Evaluation of Cognitive Load Significance for Mobile Learning Application via User Interface Design Violations.”** Relevant as adjacent evidence that interface violations can add cognitive demands in mobile learning.
4. **Orío-Aparicio et al. (2025), “Cognitive accessibility in educational settings: a systematic review.”** A review-level source to inspect further before drawing detailed design conclusions.
5. **Pimenova et al. (2026), “Leveling the Playing Field: Temporal Video Segmentation for Individuals with ADHD in Computing Education.”** This concerns instructional video segmentation, not exam portal navigation; use only as adjacent evidence about reducing extraneous task demands, not as direct proof for this UI.

## Conservative design implications

- Keep the information architecture to the two requested views.
- Use consistent labels and predictable navigation.
- Keep schedule dates and subject names grouped by day; do not mix unverified exam destinations into the schedule.
- Avoid unnecessary animation, visual clutter, surprise movement, and decorative elements that compete with the schedule.
- Ensure the same information remains available without relying on color alone.
- Keep text concise and allow labels to wrap on narrow screens.
- Do not infer or collect health, disability, or exam-performance information.

## Evidence limits

The literature is mixed in domain and study design. Some papers concern instructional media, higher education, or clinical education rather than a simple secondary-school exam directory. These findings inform hypotheses and design checks; they do not establish that any one layout will work for every learner. Usability review with representative users remains necessary.

## Research sources

- WCAG 2.2: https://www.w3.org/TR/WCAG22/
- Leptos CSR deployment: https://book.leptos.dev/deployment/csr.html
- Trunk: https://trunkrs.dev/
- Vercel project configuration: https://vercel.com/docs/project-configuration
- W3C Reflow: https://www.w3.org/WAI/WCAG22/Understanding/reflow.html
- W3C Target Size (Minimum): https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
- W3C Focus Not Obscured: https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html

## Life-sciences database cross-check (PubMed / PubMed Central)

These papers were retrieved through biomedical literature indexing. They are useful as adjacent evidence for cognitive accessibility and mobile interface design; they do not establish WCAG conformance or prove that one layout is universally best.

6. **Faudzi et al. (2024), “User interface design in mobile learning applications: Developing and evaluating a questionnaire for measuring learners' extraneous cognitive load.”** The study focuses on mobile-learning UI design and extraneous cognitive load, including small-screen constraints. This is the closest match to the portal's mobile information interface. PMID: 39323808; PMCID: PMC11422584; DOI: https://doi.org/10.1016/j.heliyon.2024.e37494
7. **Moreno et al. (2023), “Designing user interfaces for content simplification aimed at people with cognitive impairments.”** Presents cognitive-accessibility patterns and reports user evaluation of a text-simplification interface. Useful for considering clear labels and plain language; not a direct exam-portal evaluation. PMID: 37361672; PMCID: PMC10036960; DOI: https://doi.org/10.1007/s10209-023-00986-z
8. **Xu et al. (2025), “A scoping review of inclusive and adaptive human-AI interaction design for neurodivergent users.”** Maps inclusive interaction approaches across neurodivergent populations. Treat as broad review evidence, not a prescriptive checklist for this static portal. PMID: 41223358; DOI: https://doi.org/10.1080/17483107.2025.2579822
9. **Williams and Hennig (2015), “Optimising web site designs for people with learning disabilities.”** Examines navigation and presentation preferences and task performance across website layouts. It supports user testing rather than assuming aesthetic preference equals task efficiency. PMCID: PMC4467236; DOI: https://doi.org/10.1111/1471-3802.12034
10. **Ali et al. (2026), “Accessibility Recommendations of Interfaces Designed for Individuals with Mental and Physical Disabilities: A Systematic Review.”** Reviews healthcare-interface accessibility literature. This is an adjacent health-interface domain; its recommendations should be cross-checked against WCAG and school-user testing. PMID: 42450979; PMCID: PMC13362216; DOI: https://doi.org/10.3390/healthcare14131968

### Evidence-to-implementation mapping

- Prefer short, predictable labels and consistent information grouping; avoid unnecessary navigation complexity.
- Keep the two primary views stable and avoid adding settings or adaptive controls without user evidence.
- Keep subject names and dates readable on small screens; allow text to wrap rather than clipping.
- Avoid using diagnosis labels, behavioral tracking, or inferred disability profiles. The portal needs no health data.
- Validate these hypotheses with task-based usability sessions. Literature from mobile learning, assistive technology, or healthcare cannot substitute for testing this specific portal.


## 29 November 2026 — CSR resilience, Trunk assets, and font delivery

- The official Leptos CSR guide confirms that Trunk emits static build artifacts into `dist/`; the app can remain statically hosted without introducing a server runtime: https://book.leptos.dev/deployment/csr.html
- The Leptos book explicitly documents the CSR trade-off: content is not rendered until the JavaScript loader and WASM bundle load. It recommends SSR or graceful-degradation techniques where a blank screen is unacceptable: https://book.leptos.dev/csr_wrapping_up.html
- This project retains CSR and adds a static HTML fallback in `index.html`. Rust mounts into `#app-root`, clears the fallback only after the WASM entrypoint executes, and then mounts the interactive Leptos view. If the app bundle fails to load, the two hub categories and the subject/date schedule remain readable.
- Trunk's asset guide documents `data-trunk rel="copy-dir"` for copying static directories, while the current project uses the default public asset directory for self-hosted fonts: https://trunk-rs.github.io/trunk/guide/assets/index.html
- web.dev recommends using font preloads selectively: they improve discovery but can compete with other critical resources. The HTML shell now preloads only the primary Bogle face; Hegarty and Westernic are discovered through the local stylesheet. The three files remain self-hosted and use `font-display: swap`: https://web.dev/learn/performance/optimize-web-fonts

These changes improve graceful degradation and reduce speculative font downloads. They do not establish performance scores or WCAG conformance; rendered browser and constrained-device testing remains required.
