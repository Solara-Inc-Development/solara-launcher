import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

test('Phase 6 wires solara-core content verification, Forge/NeoForge metadata, and read-only legacy migrator', () => {
	const contentRs = fs.readFileSync(path.join(root, 'packages/solara-core/src/content.rs'), 'utf8')
	assert.match(contentRs, /ALLOWED_CONTENT_HOSTS/)
	assert.match(contentRs, /cdn\.modrinth\.com/)
	assert.match(contentRs, /edge\.forgecdn\.net/)
	assert.match(contentRs, /pub fn safe_content_filename/)
	assert.match(contentRs, /pub fn extract_mrpack_overrides/)
	assert.match(contentRs, /missing required SHA-1 or SHA-256 checksum/)

	const migrateRs = fs.readFileSync(path.join(root, 'packages/solara-core/src/migrate.rs'), 'utf8')
	assert.match(migrateRs, /\.read_only\(true\)/)
	assert.match(migrateRs, /pub async fn migrate_legacy_profiles/)
	assert.match(migrateRs, /derive_legacy_instance_id/)

	const loadersRs = fs.readFileSync(path.join(root, 'packages/solara-core/src/loaders.rs'), 'utf8')
	assert.match(loadersRs, /Forge,/)
	assert.match(loadersRs, /NeoForge,/)
	assert.match(loadersRs, /parse_neoforge_versions_xml/)
	assert.match(loadersRs, /parse_forge_promotions_json/)

	const pluginRs = fs.readFileSync(path.join(root, 'apps/app/src/api/solara_core.rs'), 'utf8')
	assert.match(pluginRs, /solara_core_list_modloader_metadata/)
	assert.match(pluginRs, /solara_core_install_content/)
	assert.match(pluginRs, /solara_core_migrate_legacy_instances/)
	assert.match(pluginRs, /"content"/)
	assert.match(pluginRs, /"migrate"/)
	assert.match(pluginRs, /inherited_engine_removed:\s*false/)

	const bridgeTs = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/platform/solara-core.ts'),
		'utf8',
	)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_install_content/)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_migrate_legacy_instances/)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_list_modloader_metadata/)
})
