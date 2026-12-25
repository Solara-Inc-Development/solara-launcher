import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

test('Phase 4 wires solara-core Vanilla, Fabric & Quilt install pipeline live', () => {
	const mcRs = fs.readFileSync(path.join(root, 'packages/solara-core/src/minecraft.rs'), 'utf8')
	assert.match(mcRs, /pub struct DownloadPolicy/)
	assert.match(mcRs, /pub enum SolaraInstallStage/)
	assert.match(mcRs, /pub struct SolaraInstallProgress/)
	assert.match(mcRs, /pub struct SolaraInstallSummary/)
	assert.match(mcRs, /pub async fn download_verified_sha1_with_policy/)
	assert.match(mcRs, /pub async fn fetch_or_cache_version_manifest/)
	assert.match(mcRs, /pub async fn load_or_fetch_version_details/)
	assert.match(mcRs, /pub async fn sync_minecraft_files_with_progress/)
	assert.match(mcRs, /RANGE_NOT_SATISFIABLE/)
	assert.match(mcRs, /PARTIAL_CONTENT/)

	const loadersRs = fs.readFileSync(path.join(root, 'packages/solara-core/src/loaders.rs'), 'utf8')
	assert.match(loadersRs, /pub struct LoaderVersionEntry/)
	assert.match(loadersRs, /pub async fn fetch_loader_versions/)
	assert.match(loadersRs, /pub async fn load_or_fetch_loader_profile/)
	assert.match(loadersRs, /pub async fn resolve_and_merge_profile/)
	assert.match(loadersRs, /safe_version_segment/)

	const pluginRs = fs.readFileSync(path.join(root, 'apps/app/src/api/solara_core.rs'), 'utf8')
	assert.match(pluginRs, /solara_core_list_mc_versions/)
	assert.match(pluginRs, /solara_core_list_loader_versions/)
	assert.match(pluginRs, /solara_core_install_profile/)
	assert.match(pluginRs, /solara-core:\/\/install-progress/)
	assert.match(pluginRs, /"minecraft"/)
	assert.match(pluginRs, /"loaders"/)
	assert.match(pluginRs, /inherited_engine_removed:\s*false/)

	const bridgeTs = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/platform/solara-core.ts'),
		'utf8',
	)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_list_mc_versions/)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_list_loader_versions/)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_install_profile/)
	assert.match(bridgeTs, /solara-core:\/\/install-progress/)
	assert.match(bridgeTs, /onSolaraInstallProgress/)
})
