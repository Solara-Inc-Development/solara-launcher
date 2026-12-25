# Solara Launcher — Multi-Phase Migration & Optimization Plan

This document tracks the incremental replacement of inherited Modrinth/Theseus code with independently written Solara modules. Each phase leaves the launcher cleaner, faster, and tested — without breaking working gameplay, authentication, or existing user data.

> Required GPL-3.0-only and upstream attribution notices remain intact until the corresponding inherited packages (`packages/app-lib`, `packages/ui`, etc.) are actually removed.

## Baseline (`solara-alpha` / `V-0.0.120` vs import commit `41dc50f`)

- Code files in `apps/` + `packages/`: `~337k` lines (`~90.7%` originally derived; `~89.3%` excluding vendored MIT ORM `packages/toasty` at `45,693` lines).
- Already removed before Phase 1: `packages/blog`, `packages/moderation`, `packages/ariadne`, 42 unused `packages/api-client` modules, commercial SaaS packages, and major Home/Sidebar/Skins/ModPackInstaller UI surfaces in `apps/app-frontend`.
- Independent crate already present in workspace (not yet wired live): `packages/solara-core` (`1,711` lines: `hash.rs`, `jre.rs`, `launch.rs`, `loaders.rs`, `minecraft.rs`, `paths.rs`).

## Phases

### Phase 1 — Dead Staff/Web Cleanup & HTTP Resilience (in progress on `solara-alpha`)
- **Remove:**
  - `packages/ui/src/components/external_files/` (14 files, Modrinth staff attribution/permissions database tool)
  - 8 unused `packages/ui/src/components/content/` widgets (keeping `NewsArticleCard.vue`)
  - 2 unused `packages/ui/src/layouts/wrapped/settings/` account panels (keeping `language-settings/`)
  - `packages/ui/src/composables/globals.ts`
  - 5 Modrinth staff moderation modals inside `packages/ui/src/layouts/shared/user-profile/`
  - `packages/assets/illustrations/server-invite-friends.png`
  - 6 unused `packages/api-client` modules (`labrinth/attribution`, `labrinth/external-projects`, `labrinth/globals`, `labrinth/moderation`, `paper`, `purpur`)
  - Unused `stripePublishableKey` in `apps/app-frontend/src/config.ts` and dead `NodeAuthFeature`/`PanelVersionFeature` middleware in `modrinth-client.ts`
- **Add / Optimize:**
  - `apps/app-frontend/src/platform/solara-http-policy.ts` (explicit 12s timeout, bounded weak-internet retry policy, fail-fast disabled-host check)
  - `tests/phase1-cleanup.test.mjs` regression coverage
- **Win:** Lighter bundle/typecheck surface, zero upstream staff moderation modals in desktop, cleaner catalog HTTP path.

### Phase 2 — Shared Instances, Archon & Kyros Decoupling
- **Remove:** `shared-instances` UI/runtime (42 files), `archon` & `kyros` API client modules (13 files), `CreationFlowModal` server-hosting branches, `useServerIcon` hosting icon queries, and `labrinth/state` coupling to `iso3166`/`collections`.
- **Add / Optimize:** Smaller Solara-owned local instance creation/install wizard and streamlined download manager (local installs only, zero dead remote-sync polling).

### Phase 3 — `solara-core` Slice A: Java Probing & File Verification
- **Wire live:** `packages/solara-core/src/{hash.rs, jre.rs, paths.rs}` behind Tauri commands in `apps/app/src/api/`.
- **Add / Optimize:** Faster parallel SHA-1/SHA-256 verification and automatic Java discovery with explicit caching and clear missing-Java errors.

### Phase 4 — `solara-core` Slice B: Vanilla, Fabric & Quilt Install Pipeline
- **Wire live:** `packages/solara-core/src/{minecraft.rs, loaders.rs}` with bounded concurrent downloads and resume/retry.
- **Add / Optimize:** Reduced duplicate metadata parsing, unified Solara install progress events, and strict checksum validation.

### Phase 5 — `solara-core` Slice C: Direct JVM Launch & Local SQLite Store
- **Replace:** `packages/app-lib` launch orchestration and `packages/toasty` (`45.7k` lines) with `solara-core` `launch.rs` + lean direct SQLite migrations (preserving existing user instances and worlds).
- **Add / Optimize:** Faster startup, lower memory footprint, smaller Windows executable, and removal of unused `toasty` compile time.

### Phase 6 — `solara-core` Slice D: Forge/NeoForge & Engine Exit
- **Complete:** Forge/NeoForge installation + Modrinth/CurseForge content install in `solara-core`, retire `packages/app-lib` and unused helper crates, then update provenance notices honestly once removed.

### Phase 7 — Native Solara UI Kit & Legacy `packages/ui` Retirement
- **Replace:** Remaining `packages/ui` components/layouts (including `user-profile` and `console`/`files-tab` shared layouts) with lightweight Solara-owned Vue components and trimmed locales.
- **Win:** Full UI independence, faster Vite builds, and smaller renderer memory usage.
