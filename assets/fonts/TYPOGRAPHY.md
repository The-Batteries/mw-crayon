# CRAYON Typography — MoonWitness Edition

Drop-in typography contract for `apps/web/src/index.css`.

```css
@import "../assets/fonts/fonts.css"; /* adjust path relative to your entry */
```

## Families

| Token | Family | Role | Fallback |
|---|---|---|---|
| `--font-display` | **Space Grotesk** | Wordmark accents, headings, hero, numerals | Inter → ui-sans-serif → system-ui |
| `--font-sans` | **Inter** | UI chrome, body, tables, forms | ui-sans-serif → system-ui → Segoe UI |
| `--font-mono` | **JetBrains Mono** | Code, IDs, logs, eyebrows, badges, proof hashes | ui-monospace → SFMono-Regular → Menlo |

All `@font-face` blocks use `font-display: swap`, `local()` first, and optional local `woff2` URLs. The Google Fonts `@import` is enhancement only; the system stacks are the guaranteed floor. Place licensed `SpaceGrotesk-Regular.woff2`, `Inter-Regular.woff2`, and `JetBrainsMono-Regular.woff2` next to `fonts.css` to ship self-hosted.

## Scale (1.250 major third, 16px root)

| Token | rem | px | Use |
|---|---|---|
| `--text-2xs` | 0.6875 | 11 | badges, eyebrow caps |
| `--text-xs` | 0.75 | 12 | meta, captions |
| `--text-sm` | 0.875 | 14 | secondary UI, dense tables |
| `--text-base` | 1 | 16 | body |
| `--text-lg` | 1.25 | 20 | lede, card titles |
| `--text-xl` | 1.5625 | 25 | section headers (h3) |
| `--text-2xl` | 1.9531 | 31.25 | h2 |
| `--text-3xl` | 2.4414 | 39.06 | feature headlines |
| `--text-4xl` | 3.0518 | 48.83 | page titles |
| `--text-5xl` | 3.8147 | 61.04 | hero |

Line heights: `--leading-tight` 1.1 (display), `--leading-snug` 1.35 (titles), `--leading-normal` 1.6 (body). Tracking: `--tracking-tight` `-0.02em` for display, `--tracking-caps` `0.12em` for mono eyebrows.

## Voice rules

- Never set the wordmark or headings in the mono family. Mono is reserved for evidence: timestamps, universe IDs (`u01`…`u12`), verification strings, log lines.
- Use sentence case everywhere except the three brand strings, which are always uppercase: `CRAYON`, `COLORING UNIVERSE`, `MOONWITNESS`.
- Keep the subtitle of the lockup at 11px mono / 1.6px tracking / `#94A3B8`; do not letterspace the display face above `0.02em`.
- Minimum legible sizes: 11px mono, 12px sans. Below that, scale the whole lockup, never the type alone.
