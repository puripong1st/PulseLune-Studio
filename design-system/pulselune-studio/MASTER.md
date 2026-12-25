# PulseLune Studio v3.3.0 — Design System (Precision Broadcast Console · 60:30:10)

## Direction
- **Mode:** Operate (low-light streaming studio & gaming PC companion).
- **Aesthetic:** Precision Broadcast Console — flat OLED Obsidian dark surfaces, crisp `1px` structural borders, **zero `backdrop-filter: blur()`** and **zero decorative nebula gradients** (keeps Gaming PC GPU load near `0.0%`).
- **Color Balance (Strict 60:30:10):**
  - **60% Base (Canvas & Recessed Wells):** Deep low-glare Obsidian `#090C12` + recessed input/meter background `#0C111A`.
  - **30% Structural (Surfaces, Borders & Neutral Ink):** Elevated Slate `#131A26` (panels, rail, top/bottom bars), `#1B2434` (controls/keycaps), `#243044` (hover), `#2F3E56` (decorative hairline dividers), `#597193` (interactive borders — WCAG 1.4.11 `≥3.1:1`), neutral text `#F1F5F9` / `#A8B6CA` / `#94A3B8` (WCAG AA `≥4.66:1` even on tinted badges).
  - **10% Accent + Semantic States ONLY:**
    - Brand / Focus / Primary CTA: **Electric Sky** `#38BDF8` (`--accent`), `#041522` ink (`8.63:1`).
    - Semantic Live / Connected / Active Scene: `#22C55E` (`--live`), `#86EFAC` text (`9.79:1`).
    - Semantic Warning / Update / Standby: `#F59E0B` (`--warn`), `#FDE68A` text.
    - Semantic Danger (REC / Mic Muted / Camera Privacy / Panic BRB / Quit): solid `#DC2626` with `#FFFFFF` (`4.83:1`), hover `#B91C1C`, dark-surface icon `#F87171` (`5.63–6.27:1`).
- **Single Source of Truth:** Both Desktop Console (`index.html`) and Mobile Deck (`deck.html`) load `/glass.css` directly — zero forked `:root` tokens.

## Typography
- Primary UI: `"Sarabun", "Segoe UI", Tahoma, sans-serif` (bundled offline, zero CDN).
- Numeric telemetry: `font-variant-numeric: tabular-nums` on every live value (`FPS`, `Mbps`, `dBFS`, `%`, `IP:Port`, `PIN`).
- Minimum body/control font size: `12px` so Thai tone marks and diacritics remain legible on both desktop and mobile.

## Spacing & Radii
- Base grid: `4px` (`8 / 12 / 16 / 20 / 24px`).
- Panel radius: `12px`. Control/Input radius: `8px`. Keycap radius: `14px` (`--r-key`). Status pill: `999px`.
- Elevation: strictly `1px solid var(--border)` / `var(--border-strong)` (never stack heavy shadow + blur).

## Architecture Rules
1. **5-Step First-Run Wizard** (`setup_completed === false`): `1. OBS -> 2. Screen -> 3. Mic -> 4. Camera (optional) -> 5. Mobile Deck QR`. Interactive stepper, skippable per step, `#pin=` kept out of raw text display.
2. **Desktop Studio Shell:** Left Rail Sidebar (`216px`, 5 views: Overview / Screen / Audio / Camera & Deck / Settings) + `48px` Top Telemetry Bar + `52px` Bottom Quick Bar (Mic Mute + isolated Panic BRB). Full responsive support for `1280×800`, `1180×720`, `1024×768`, narrow split (`781–840px`), portrait phone (`390×844`), and landscape phone (`844×390`).
3. **Single OBS Host Control:** Primary Streaming PC IP lives once on Overview and syncs cleanly to Screen, Network, and OBS Bridge pairing.
4. **Audio Desk Balance:** Clean 2-pane desktop layout (`Mixer + Mic` left, `Per-App Router` full-height right) — zero orphan 3rd panel.
5. **Mobile Deck (`deck.html`):** Elgato-grade `3×2` / `4×2` keycap grid + Vertical Tactile Faders (`Game / Chat / Music / Mic`) + live OBS Scene selector + isolated right-hand `BRB` panic guard. Every interactive touch target `≥44px`, landscape media rules win over tablet width, semantic LED states (**Recording / Muted / Privacy = Red**, **Active Scene / Live = Green**).
6. **Zero emoji in controls:** Crisp inline Lucide-style SVGs only (`stroke-width: 1.8`).
7. **Accessibility:** Visible `2px solid var(--accent)` focus rings, explicit `aria-label` on icon-only and unlabeled controls, in-app `<dialog>` confirmations instead of native blocking `confirm()`, `prefers-reduced-motion` respected.
