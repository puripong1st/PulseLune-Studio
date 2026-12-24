# PulseLune Studio v3.0.0 — Design System (Precision Broadcast Console)

## Direction
- **Mode:** Operate (low-light streaming studio & gaming PC companion).
- **Aesthetic:** Precision Broadcast Console — flat OLED dark surfaces, crisp `1px` hairline borders, **zero `backdrop-filter: blur()`** and **zero decorative nebula gradients** (keeps Gaming PC GPU load near `0.0%`).
- **References:** Elgato Stream Deck, Wave Link, DaVinci Resolve panels, Linear dark mode.

## Three-Layer Tokens

### Primitives
- `--canvas: #090C12` (true low-glare OLED background)
- `--surface: #10151E` (primary panel / sidebar / topbar)
- `--surface-raised: #161D29` (interactive controls, inputs, keycaps)
- `--surface-hover: #1E2736`
- `--border: #222C3D` (`1px` structural hairline)
- `--border-strong: #314057`
- `--text: #F1F5F9` (contrast > 14:1 on `--surface`)
- `--text-muted: #94A3B8` (contrast > 5.8:1 on `--surface`)
- `--text-subtle: #64748B`
- `--accent: #38BDF8` (primary actions, active nav, audio meters)
- `--accent-ink: #041522`
- `--live: #22C55E` (connected, streaming, active scene)
- `--warn: #F59E0B` (warnings, update available)
- `--danger: #EF4444` (Mute, REC, Stop, Panic BRB, Quit)

### Typography
- Primary UI: `"Sarabun", "Segoe UI", Tahoma, sans-serif` (bundled offline, zero CDN).
- Numeric telemetry: `font-variant-numeric: tabular-nums` on every live value (`FPS`, `Mbps`, `dBFS`, `%`, `IP:Port`, `PIN`).
- Type scale: Page title `22px/700`, Panel title `15px/600`, Body `14px/1.45`, Control label `13px/600`, Meta `12px/500`.

### Spacing & Radii
- Base grid: `4px` (`8 / 12 / 16 / 20 / 24px`).
- Panel radius: `12px`. Control/Input radius: `8px`. Keycap radius: `14px`. Status dot/pill: `999px`.
- Elevation: strictly `1px solid var(--border)` (never stack heavy shadow + blur).

## Architecture Rules
1. **5-Step First-Run Wizard** (`setup_completed === false`): `1. OBS -> 2. Screen -> 3. Mic -> 4. Camera (optional) -> 5. Mobile Deck QR`. Skippable per step, persisted in `settings.json`, reopenable from Settings.
2. **Desktop Studio Shell:** Left Rail Sidebar (`212px`, 5 views: Overview / Screen / Audio / Camera & Deck / Settings) + `48px` Top Telemetry Bar + `52px` Bottom Quick Bar (Mic Mute + isolated Panic BRB).
3. **Mobile Deck (`deck.html`):** Elgato-grade `3x2` / `4x2` keycap grid + side-by-side **Vertical Tactile Faders** (`Game / Chat / Music / Mic`) + live OBS Scene selector + isolated right-hand `BRB` panic guard. Supports portrait & landscape.
4. **Zero emoji in controls:** Crisp inline Lucide-style SVGs (`stroke-width: 1.75`, consistent box).
5. **Accessibility:** Visible `2px solid var(--accent)` focus rings, `44px` min touch targets on mobile Deck, `prefers-reduced-motion` respected.
