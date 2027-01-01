# Kadro

Standalone video studio extracted from [kiri](https://github.com/andersimon/kiri) (`src/studio/`).

## Why
The video studio (`/video`, shot queue, providers, ffmpeg assembly, rig catalog) adds background work and binary weight that most kiri users do not need. Kadro isolates it into its own repository while keeping kiri's optional `--features studio` integration seam intact.

## Layout
- `src/studio/` — full studio source extracted from `kiri`:
  - Headless core: `models.rs`, `choose.rs`, `price.rs`, `budget.rs`, `provider.rs`, `fal.rs`, `kie.rs`, `pika.rs`, `replicate.rs`, `runware.rs`, `vercel.rs`, `queue.rs`, `clip.rs`, `ffmpeg.rs`, `cast.rs`, `manifest.rs`
  - UI & views: `reel.rs`, `card.rs`, `preview.rs`, `pane.rs`, `videos.rs`, `stills.rs`, `rig_view.rs`
  - Rig management: `rig/`
- `pruebas/` — studio test harness (`studio.mjs`) and scripts (`guiones/studio-*`)

## Status
This initial extraction preserves every studio file and script from `kiri` untouched.
`kiri` itself still builds cleanly without studio by default (studio is only enabled with `--features studio`).

### Next steps to finish standalone decoupling
1. Extract or shim the shared `kiri` helpers used inside `src/studio/` (`claves`, `tema`, `i18n`, `proceso`).
2. Wire `standalone-ui` in `Cargo.toml` to launch `Studio` directly via GPUI.
3. Once Kadro builds and runs standalone, `kiri` can either point its optional `studio` feature at Kadro or remove `src/studio/`.
