# MoonWitness × CRAYON — Brand DNA

**Official brand guidelines · v1.0 · MoonWitness / CRAYON COLORING UNIVERSE**

> We observe with proof. We stay inside the lines. We color the universes.

---

## 1. DNA synthesis

Two systems meet at one point: **the witness who colors**.

**MoonWitness** contributes the epistemology. Its symbol is the lunar crescent: an arc observed, measured, and attested — never assumed. Its ground is cosmic midnight obsidian `#09090B`; its light is lunar silver `#E2E8F0`. Its promise is evidence: every claim carries its own trace, every action has an author, every deviation from the line is visible.

**CRAYON COLORING UNIVERSE** contributes the expression. Twelve spectral universes are twelve domains of one native product; five lead spectral inks — cyan `#22D3EE`, violet `#8B5CF6`, magenta `#EC4899`, amber `#F59E0B`, emerald `#10B981` — are the visible signature of a system that is both rigorous and playful. The faceted crayon prism is the instrument: a single tool, many refractions.

**The synthesis:** the crescent is the observer; the prism is the maker. The crescent opens toward the prism — proof points at creation. The crayon does not scribble outside the form; it fills a universe defined by a line. Colour is not decoration here, it is a **legend**: each ink maps to a domain, so a colour is a verifiable claim about where work happened.

**Brand idea:** *Observed, then colored.* Nothing in CRAYON is unattributable; nothing in MoonWitness is unexpressed.

### Product truth this DNA serves

One native product, twelve universes: Core, AI, Agent, Developer, Automation, Work, Knowledge, Cloud, Network, Business, Growth, Observability. The mark's five inks stand for the five lead spectral channels that recur across all twelve universe icons (`assets/icons/u01`…`u12`).

---

## 2. Palette tokens

### 2.1 Foundations

| Token | Name | HEX | HSL | OKLCH | Role |
|---|---|---|---|---|---|
| `mw-obsidian` | Cosmic Midnight Obsidian | `#09090B` | `hsl(240 18% 4%)` | `oklch(0.141 0.004 286)` | Canvas, primary ground |
| `mw-silver` | Lunar Silver | `#E2E8F0` | `hsl(214 6% 91%)` | `oklch(0.929 0.013 256)` | Primary ink, light-mode ink inverse |
| `mw-muted` | Eclipse Mist | `#94A3B8` | `hsl(215 16% 65%)` | `oklch(0.713 0.034 257)` | Subtitle, metadata |
| `mw-surface` | Shadow Surface | `#121216` | `hsl(240 10% 8%)` | `oklch(0.175 0.006 286)` | Panels |
| `mw-surface-raised` | Crescent Highlight | `#18181B` | `hsl(240 6% 10%)` | `oklch(0.207 0.007 286)` | Cards, gradient stop |

Never lighten obsidian above `#18181B` for a primary panel — the lunar silver must always read as light against dark, not grey against grey.

### 2.2 Five spectral inks

| Token | Universe channel | HEX | HSL | OKLCH |
|---|---|---|---|---|
| `crayon-cyan` | Signal / Core | `#22D3EE` | `hsl(188 86% 53%)` | `oklch(0.797 0.134 212)` |
| `crayon-violet` | Intelligence / AI | `#8B5CF6` | `hsl(258 63% 66%)` | `oklch(0.606 0.219 293)` |
| `crayon-magenta` | Agency / Agent | `#EC4899` | `hsl(330 69% 60%)` | `oklch(0.656 0.212 354)` |
| `crayon-amber` | Motion / Automation | `#F59E0B` | `hsl(38 96% 50%)` | `oklch(0.769 0.165 70)` |
| `crayon-emerald` | Proof / Verified | `#10B981` | `hsl(160 91% 39%)` | `oklch(0.696 0.149 162)` |

```css
:root {
  --mw-obsidian: #09090B; --mw-silver: #E2E8F0; --mw-muted: #94A3B8;
  --crayon-cyan: #22D3EE; --crayon-violet: #8B5CF6; --crayon-magenta: #EC4899;
  --crayon-amber: #F59E0B; --crayon-emerald: #10B981;
 /* modern color spaces, with the hex above as the fallback */
  --mw-obsidian-oklch: oklch(0.141 0.004 286);
  --crayon-cyan-oklch: oklch(0.797 0.134 212);
 --crayon-violet-oklch: oklch(0.606 0.219 293);
 --crayon-magenta-oklch: oklch(0.656 0.212 354);
  --crayon-amber-oklch: oklch(0.769 0.165 70);
  --crayon-emerald-oklch: oklch(0.696 0.149 162);
}
```

Spectrum gradient (ordered, never re-ordered): cyan → violet → magenta → amber → emerald at 0 / 25 / 50 / 75 / 100%.

### 2.3 Contrast discipline

- Silver `#E2E8F0` on obsidian `#09090B`: **17.4:1** — body and headings.
- Muted `#94A3B8` on obsidian: **8.6:1** — metadata, subtitle only.
- Spectral inks are **accents, never paragraph color**. Use them for strokes ≤2px, at 24px+ display type, or as fills on a 44px+ graphic surface. Check contrast before using amber or cyan as text on silver.
- Emerald is reserved for verified / attestable states. Do not use it for decorative links.

---

## 3. Mark system

| File | Use |
|---|---|
| `assets/svg/crayon-logo.svg` | Full-color primary mark, 64×64, dark ground. Product chrome, about pages, splash. |
| `assets/svg/crayon-logo-wordmark.svg` | Horizontal lockup: emblem + vector `CRAYON` + `COLORING UNIVERSE · MOONWITNESS`. Headers, docs, press. |
| `assets/svg/crayon-logo-mono-light.svg` | Single-ink for **light** backgrounds (`currentColor` = `#09090B`). |
| `assets/svg/crayon-logo-mono-dark.svg` | Single-ink for **dark** backgrounds (`currentColor` = `#E2E8F0`). |
| `assets/svg/crayon-favicon.svg` | 32×32 crisp integer-snapped mark. No filters, no micro-detail. |
| `assets/svg/crayon-badge-moonwitness.svg` | `MOONWITNESS · VERIFIED INSIDE THE LINES` attestation badge. |

**Anatomy.** (1) Lunar crescent with a 1px inner cut — the witness; (2) cyan proof arc + proof dot — the measured observation; (3) four-point lunar star — the attestation; (4) faceted crayon prism, rotated −30°, with a silver cap and cyan→violet→magenta body — the maker; (5) amber + magenta tip — the applied ink; (6) five short spectral strokes — the universes.

### 3.1 Clearspace

Use the crescent radius as the unit: **1x = 8px at 64px mark size**. Minimum clearspace is **1x on all sides** (8px); around the wordmark use half the emblem height (36px) at left and right, and 1x above/below. Never crop the spectral strokes at the lower right. they are part of the mark, not a shadow.

Minimum sizes: **24px** for the standalone mark, **160px wide** for the horizontal lockup, **32px** for the badge's original artboard. Below these, use the favicon or the badge only.

### 3.2 Monochrome usage

- Never tint the full-color mark, recolor one facet, or drop the crescent. Use the provided mono files.
- Mono light and mono dark are **the same geometry**; only `currentColor` changes. Set `color` on the `<img>` wrapper or inline the SVG and let CSS inherit.
- On photographs or gradients, place the mark on an obsidian or silver plate first; never rely on the background for contrast.
- Do not add drop shadows, glows, bevels, outlines, or rotate the lockup. The only approved rotation is the prism's internal −30°.
- The badge appears only where an actual verification/audit boundary exists. Using it decoratively is a brand violation: a claim without proof contradicts MoonWitness.

---

## 4. Icon system — 12 universes

`assets/icons/u01-core.svg` … `u12-observability.svg`. Shared contract: 24×24 viewBox, transparent background, `stroke="currentColor"`, 2px stroke, round caps and joins, one fixed spectral accent per universe, `<title>` for accessibility.

| ID | Universe | Accent |
|---|---|---|
| u01 | Core | cyan |
| u02 | AI | violet |
| u03 | Agent | magenta |
| u04 | Developer | amber |
| u05 | Automation | emerald |
| u06 | Work | cyan |
| u07 | Knowledge | violet |
| u08 | Cloud | magenta |
| u09 | Network | amber |
| u10 | Business | emerald |
| u11 | Growth | magenta |
| u12 | Observability | cyan |

Icons inherit text color; size with `width/height: 24px` or `1em`. Do not alter stroke weight or swap the accent — the accent is a semantic legend, not a preference.

---
## 5. Typography

Families, tokens, scale, and drop-in CSS live in [`assets/fonts/fonts.css`](./fonts/fonts.css) and [`assets/fonts/TYPOGRAPHY.md`](./fonts/TYPOGRAPHY.md).

- `--font-display: 'Space Grotesk'` — headings, hero, numerals.
- `--font-sans: 'Inter'` — UI and body.
- `--font-mono: 'JetBrains Mono'` — code, IDs, eyebrows, proof strings.
- Scale: 11 / 12 / 14 / 16 / 20 / 25 / 31 / 39 / 49 / 61px (1.250 major third).
- Uppercase is reserved for `CRAYON`, `COLORING UNIVERSE`, `MOONWITNESS`, and mono eyebrows. Everything else is sentence case.

---
## 6. Taglines

**Primary**
> Observing with proof. Staying inside the lines.

**Product**
> One native product. Twelve coloring universes.

**MoonWitness**
> Verified inside the lines.

**Maker**
> Color every universe. Leave the evidence.

**Short / badge**
> MOONWITNESS · VERIFIED INSIDE THE LINES

Do not invent "AI-powered" superlatives. The brand claims observability, not omnipotence.

---
## 7. Hero copy

**Hero headline**
> **Every universe, colored. Every action, witnessed.**

**Hero subhead**
> CRAYON is one native environment for the twelve universes you work in — AI, agents, code, automation, knowledge, cloud, network, business, and beyond. MoonWitness runs through all of it: a visible line, an attributable action, and proof that the work stayed inside it.

**Hero eyebrow** (mono caps)
> `MOONWITNESS × CRAYON — COLORING UNIVERSE`

**Primary CTA:** `Enter the Universe`  **Secondary CTA:** `See the Proof`

**Feature strip**
> **12 universes** — one shared kernel.  **One line** — every action attributable.  **Five inks** — a legend you can verify.

**Footer signature**
> CRAYON — COLORING UNIVERSE · Observing with proof, staying inside the lines.

---
## 8. Usage checklist

- [ ] Full-color mark on obsidian or a dark plate; silver mark on light plates.
- [ ] Minimum clearspace respected; spectral strokes uncropped.
- [ ] Universe icon accent matches its semantic ID.
- [ ] Mono asset chosen by background, then recolored via `currentColor` only.
- [ ] Verification badge used only for real attestations.
- [ ] Type follows the three-font contract; no fourth family.
- [ ] Every claim in copy is checkable — *observing with proof* is the brand, not a slogan.

---
## 9. Saved Visual References (`assets/references/`)

| File | Theme / Role |
|---|---|
| `assets/references/ref-01-rocksoul-diary-1.jpg` | ROCKSOUL comic diary layout, halftone moon, torn archival stickers |
| `assets/references/ref-02-rocksoul-diary-2.jpg` | ROCKSOUL cosmic rooftop, handwriting captions, yellow highlighter labels |
| `assets/references/ref-03-shadow-command-center-v1.jpg` | SHADOW Command Center UI: magenta/yellow/cyan punk-zine bento & studio panels |
| `assets/references/ref-04-moonwitness-landing.jpg` | MOONWITNESS landing: halftone moon, jagged 3-spike crown, constellation map |
| `assets/references/ref-05-shadow-command-center-v2.jpg` | SHADOW Command Center v2: sidebar, KPI ribbon, workflow, mission queue, archive |
| `assets/references/ref-06-allah-war-room-1.jpg` | A-L-L-A-H War Room: 99 AI agents, operation flow strip, evidence stack |
| `assets/references/ref-07-allah-war-room-2.jpg` | A-L-L-A-H War Room v2: threat radar, mission checklists, war flow |
| `assets/references/ref-08-allah-nine-worlds-crayon.jpg` | Nine Worlds ecosystem map placing World 06 `CRAYON` in the A-L-L-A-H universe |
| `assets/references/ref-09-allah-empire-of-light-v1.jpg` | **Flagship #1:** A-L-L-A-H.com Empire of Light × Nine Worlds (`06 CRAYON` + MoonWitness + ROCKSOUL) |
| `assets/references/ref-10-allah-empire-of-light-v2.jpg` | **Flagship #2:** A-L-L-A-H.com Empire of Light v2 × Nine Worlds (`06 CRAYON` + Qur'an/Hadith/Science/History/Tech) |
