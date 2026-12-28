# Solara Launcher — Multi-Phase Migration & Optimization Plan

This document tracks the incremental replacement of inherited Modrinth/Theseus code with independently written Solara modules. Each phase leaves the launcher cleaner, faster, and tested — without breaking working gameplay, authentication, or existing user data.

> Required GPL-3.0-only and upstream attribution notices remain intact until the corresponding inherited packages (`packages/app-lib`, `packages/ui`, etc.) are actually removed.

## Baseline (`solara-alpha` / `V-0.0.120` vs import commit `41dc50f`)

- Code files in `apps/` + `packages/`: `~337k` lines (`~90.7%` originally derived; `~89.3%` excluding vendored MIT ORM `packages/toasty` at `45,693` lines).
- Already removed before Phase 1: `packages/blog`, `packages/moderation`, `packages/ariadne`, 42 unused `packages/api-client` modules, commercial SaaS packages, and major Home/Sidebar/Skins/ModPackInstaller UI surfaces in `apps/app-frontend`.
- Independent crate already present in workspace: `packages/solara-core` (`1,711` lines: `hash.rs`, `jre.rs`, `launch.rs`, `loaders.rs`, `minecraft.rs`, `paths.rs`).

## Phases

### Phase 1 — Dead Staff/Web Cleanup & HTTP Resilience (completed on `solara-alpha` `fd15a67`)
- **Removed:**
  - `packages/ui/src/components/external_files/` (14 files, Modrinth staff attribution/permissions database tool) and dead `createAttributionGroupTitle` re-export
  - 8 unused `packages/ui/src/components/content/` widgets (keeping `NewsArticleCard.vue`)
  - 2 unused `packages/ui/src/layouts/wrapped/settings/` account panels (keeping `language-settings/`)
  - `packages/ui/src/composables/globals.ts`
  - 6 Modrinth web-only/staff moderation modals inside `packages/ui/src/layouts/shared/user-profile/`
  - `packages/assets/illustrations/server-invite-friends.png`
  - 6 unused `packages/api-client` modules (`labrinth/attribution`, `labrinth/external-projects`, `labrinth/globals`, `labrinth/moderation`, `paper`, `purpur`) plus 7 dead `archon/index.ts` exports
  - Unused `stripePublishableKey` in `apps/app-frontend/src/config.ts` and dead `NodeAuthFeature`/`PanelVersionFeature` middleware in `modrinth-client.ts`
- **Added / Optimized:**
  - `apps/app-frontend/src/platform/solara-http-policy.ts` (explicit 12s timeout, bounded weak-internet retry policy, fail-fast disabled-host check)
  - `tests/phase1-cleanup.test.mjs` regression coverage

### Phase 2 — Shared Instances Runtime Decoupling (Slice 2A completed on `solara-alpha`)
- **Removed (Slice 2A):**
  - Dead background poller `apps/app-frontend/src/app/runtime/use-shared-instance-lock-sync.ts`
  - Dead mounted modal/handler trees: `shared-instance-invite-handler/` (4 files), `shared-instance-lock-notice.vue`, `shared-instance-modals.vue`, `remove-shared-instances-modal.vue`
  - Replaced `App.vue` lock-sync polling and invite notification handlers with zero-overhead local-only guards.
- **Added / Optimized:**
  - `apps/app-frontend/src/platform/solara-local-only.ts` (explicit disabled-remote-feature registry)
  - Zero-overhead no-op `setupSharedInstanceActionsProvider()` in `actions-context.ts`
- **Remaining (Slice 2B):** Retire remaining `shared-instances` / `archon` / `kyros` types & `CreationFlowModal` server-hosting branches once local-only install flow replaces them.

### Phase 3 — `solara-core` Slice A: Java Probing & File Verification (wired live on `solara-alpha`)
- **Wired live:** Added `solara-core` dependency to `apps/app/Cargo.toml`, created Tauri plugin `apps/app/src/api/solara_core.rs` (7 live commands covering `hash`, `jre`, `paths`, plus honest `solara_core_status`), registered it in `apps/app/src/main.rs`, and added typed frontend bridge `apps/app-frontend/src/platform/solara-core.ts`.
- **Tested:** Unit tests inside `packages/solara-core` and `apps/app/src/api/solara_core.rs` plus `tests/phase2-3-migration.test.mjs`.

### Phase 4 — `solara-core` Slice B: Vanilla, Fabric & Quilt Install Pipeline (wired live on `solara-alpha`)
- **Wired live:**
  - `packages/solara-core/src/{minecraft.rs, loaders.rs, paths.rs, hash.rs}` now implement `DownloadPolicy` (bounded retries/backoff honoring `Retry-After`, HTTP `Range` `.part` resume, `416` stale partial cleanup, size + streaming SHA-1 checks), disk metadata caching for Mojang manifest/version JSON and Fabric/Quilt overlays, `rel_path` library dedup, asset SHA-1 hash dedup, `safe_version_segment` validation, atomic sequence-numbered `.tmp` writes, and unified `SolaraInstallProgress` events.
  - Added Fabric & Quilt version listing (`fetch_loader_versions`) and `resolve_and_merge_profile` helper.
  - Exposed `solara_core_list_mc_versions`, `solara_core_list_loader_versions`, and `solara_core_install_profile` (emitting `solara-core://install-progress`) in `apps/app/src/api/solara_core.rs` with isolated default storage under `<local_data>/in.solara.launcher/solara-core`, plus typed frontend bridge helpers in `apps/app-frontend/src/platform/solara-core.ts`.
  - Updated `solara_core_status` honestly to `["hash", "jre", "paths", "minecraft", "loaders"]` while keeping `inherited_engine_removed: false`.
- **Tested:** Rust unit + in-process localhost mock HTTP server tests in `packages/solara-core` (retry on `503`, fail-fast `404`, `206` resume, `416` recovery, corrupt `.part` cleanup on SHA-1 mismatch, metadata cache hits, asset/library dedup, Fabric/Quilt version list & cache, ordered progress events), `apps/app/src/api/solara_core.rs` tests, and `tests/phase4-install-pipeline.test.mjs`.

### Phase 5 — `solara-core` Slice C: Direct JVM Launch & Lean Local SQLite Store (wired live on `solara-alpha`)
- **Wired live:**
  - Added independent `packages/solara-core/src/store.rs` (`SolaraStore` backed directly by `sqlx` SQLite WAL — zero `toasty` dependency) with schema versioning (`solara_schema_meta`), `solara_instances`, `solara_launch_history` (cascading delete + transactional play-time tracking), `solara_settings` (blocking token/password/secret keys defensively), and `import_instance_if_missing` for safe future migration.
  - Hardened `packages/solara-core/src/launch.rs` with `validate_launch_config`, expanded `redacted_args` (`--accessToken`, `--clientId`, `--xuid`, `-Dminecraft.api.auth.token`), `extract_all_natives` (ZipSlip-safe), `prepare_and_build_launch_command`, and `LaunchProcessPreview`.
  - Exposed 7 new IPC commands in `apps/app/src/api/solara_core.rs` (`solara_core_store_stats`, `solara_core_list_instances`, `solara_core_create_instance`, `solara_core_update_instance`, `solara_core_delete_instance`, `solara_core_launch_history`, `solara_core_preview_launch`) against an isolated `solara.db` under `<local_data>/in.solara.launcher/solara-core/solara.db`, plus typed bridge functions in `apps/app-frontend/src/platform/solara-core.ts`.
  - Updated `solara_core_status` honestly to `["hash", "jre", "paths", "minecraft", "loaders", "launch", "store"]` with `inherited_engine_removed: false`.
- **Tested:** Rust unit tests in `packages/solara-core/src/{store,launch}.rs` (CRUD, cascade delete, WAL reopen persistence, validation, secret-key rejection, ZipSlip rejection, redaction), `apps/app/src/api/solara_core.rs`, and `tests/phase5-launch-store.test.mjs`.

### Phase 6 — `solara-core` Slice D: Content Verification, Forge/NeoForge Metadata & Read-Only Legacy Migrator (wired live on `solara-alpha-phase6`)
- **Wired live:**
  - Added `packages/solara-core/src/content.rs`: `safe_content_filename`, HTTPS CDN allowlist (`cdn.modrinth.com`, `edge.forgecdn.net`, `mediafilez.forgecdn.net`, `media.forgecdn.net`), mandatory checksum check in `install_content_artifact`, and ZipSlip-safe `extract_mrpack_overrides`.
  - Extended `packages/solara-core/src/loaders.rs` & `store.rs` with `Forge` and `NeoForge`, zero-dependency `parse_neoforge_versions_xml`, `parse_forge_promotions_json`, and `fetch_modloader_metadata_versions`.
  - Added `packages/solara-core/src/migrate.rs`: strictly **read-only** one-way `theseus` `profiles` → `SolaraStore` importer (`dry_run` supported, deterministic safe IDs, never reads credential tables or touches legacy DB).
  - Exposed `solara_core_list_modloader_metadata`, `solara_core_install_content`, and `solara_core_migrate_legacy_instances` in `apps/app/src/api/solara_core.rs` and `apps/app-frontend/src/platform/solara-core.ts`. Updated `solara_core_status()` honestly to `["hash", "jre", "paths", "minecraft", "loaders", "launch", "store", "content", "migrate"]` with `inherited_engine_removed: false`.
- **Remaining:** Native Forge/NeoForge installer execution, switching live UI flows over from `theseus` to `solara-core`, removing `packages/app-lib` + `packages/toasty` + unused helper crates, and updating provenance notices honestly once removed.

### Phase 7 — Native Solara UI Kit & Legacy `packages/ui` Retirement
- **Slice 7A completed locally on `solara-alpha` (`9155f54`):** Removed **65 verified dead/unreferenced Modrinth UI files** (`~6,767` lines) plus unused `packages/ui/.storybook/` and `packages/ui/wrangler.jsonc`, pruned corresponding barrel exports across 16 `index.ts` files (including `profanity-check.ts`, `user-restrictions.ts`, `attribution-moderation.ts`, `format-money.ts`, `FileUploadDropdown.vue`, `ModpackStage.vue`, `EnvironmentMigration.vue`, `EnvironmentSelector.vue`, `ProjectEnvironmentModal.vue`, `ConfirmEnvironmentModal.vue`, `ConfirmBulkUpdateModal.vue`, `DropdownSelect.vue`, `FloatingPanel.vue`, `AutoBrandIcon.vue`, and 50+ other dead widgets), and added `tests/phase7-ui-cleanup.test.mjs`.
- **Slice 7B completed locally on `solara-alpha`:** Added independent Solara UI kit under `apps/app-frontend/src/solara-ui/` (`createContext`, `useDebugLogger`, `useFormatBytes`, `Admonition`, `BulletDivider`, `Checkbox`, `TagItem`, `Toggle` — zero `@modrinth/ui` imports) and migrated **74 imports across 69 files** in `apps/app-frontend/src/` from `@modrinth/ui` to `@/solara-ui`, verified by `tests/phase7b-solara-ui-kit.test.mjs`.
- **Slice 7C completed on `solara-alpha` (`d0eca04`):** Added independent Solara UI primitives and helpers (`Button`, `ButtonFrame`, `ButtonLink`, `IconButton`, `Input`, `InputFrame`, `Accordion`, `useScrollIndicator`, `useSavable`, `formatLoaderLabel`, and button/input TypeScript contracts — zero `@modrinth/ui`, `@modrinth/assets`, `@modrinth/api-client`, or `es-toolkit` imports) and migrated **136 import specifiers across 93 files** in `apps/app-frontend/src/` from `@modrinth/ui` to `@/solara-ui`, verified by `tests/phase7c-solara-ui-kit.test.mjs`.
- **Slice 7D completed on `solara-alpha`:** Added independent Solara UI contexts & media/loading components (`SolaraNotificationManager` + `injectNotificationManager`/`provideNotificationManager`, `IconCacheContext` + `useCachedIcon` + `FullImage` + `Avatar`, `LoadingStateProvider` + `LoadingBar` + `ReadyTransition` — zero `@modrinth/ui`, `@modrinth/assets`, or `@modrinth/api-client` imports), bridged legacy providers cleanly inside `App.vue`, and migrated **95 import specifiers across 79 files** (plus `LoadingBar` and 3 `provide*` calls in `App.vue`), verified by `tests/phase7d-solara-ui-kit.test.mjs`.
- **Remaining:** Replace remaining active `packages/ui` building blocks, i18n, and shared layouts (`NewModal`, `useVIntl` / locales, `user-profile`, `console`, `files-tab`, `content-tab`, `creation-flow-modal`) with lightweight Solara-owned Vue components and trimmed locales.
