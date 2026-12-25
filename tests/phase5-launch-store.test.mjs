import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

test('Phase 5 wires solara-core lean SQLite store and hardened JVM launch builder live', () => {
	const storeRs = fs.readFileSync(path.join(root, 'packages/solara-core/src/store.rs'), 'utf8')
	assert.match(storeRs, /pub struct SolaraStore/)
	assert.match(storeRs, /solara_instances/)
	assert.match(storeRs, /solara_launch_history/)
	assert.match(storeRs, /solara_settings/)
	assert.match(storeRs, /import_instance_if_missing/)
	assert.match(storeRs, /SqliteJournalMode::Wal/)
	assert.match(storeRs, /refusing to persist sensitive setting key/)

	const launchRs = fs.readFileSync(path.join(root, 'packages/solara-core/src/launch.rs'), 'utf8')
	assert.match(launchRs, /pub fn validate_launch_config/)
	assert.match(launchRs, /pub fn extract_all_natives/)
	assert.match(launchRs, /pub fn prepare_and_build_launch_command/)
	assert.match(launchRs, /pub struct LaunchProcessPreview/)
	assert.match(launchRs, /--clientId/)
	assert.match(launchRs, /--xuid/)

	const pluginRs = fs.readFileSync(path.join(root, 'apps/app/src/api/solara_core.rs'), 'utf8')
	assert.match(pluginRs, /solara_core_store_stats/)
	assert.match(pluginRs, /solara_core_list_instances/)
	assert.match(pluginRs, /solara_core_create_instance/)
	assert.match(pluginRs, /solara_core_update_instance/)
	assert.match(pluginRs, /solara_core_delete_instance/)
	assert.match(pluginRs, /solara_core_launch_history/)
	assert.match(pluginRs, /solara_core_preview_launch/)
	assert.match(pluginRs, /"launch"/)
	assert.match(pluginRs, /"store"/)
	assert.match(pluginRs, /inherited_engine_removed:\s*false/)

	const bridgeTs = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/platform/solara-core.ts'),
		'utf8',
	)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_create_instance/)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_list_instances/)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_preview_launch/)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_store_stats/)
})
