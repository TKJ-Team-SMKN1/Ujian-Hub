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
