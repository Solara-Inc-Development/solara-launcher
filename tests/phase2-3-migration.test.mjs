import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

const phase2Removed = [
	'apps/app-frontend/src/app/runtime/use-shared-instance-lock-sync.ts',
	'apps/app-frontend/src/components/ui/shared-instances/shared-instance-invite-handler',
	'apps/app-frontend/src/features/library/shared-instances/shared-instance-lock-notice.vue',
	'apps/app-frontend/src/features/library/shared-instances/shared-instance-modals.vue',
	'apps/app-frontend/src/features/library/shared-instances/remove-shared-instances-modal.vue',
]

test('Phase 2 removes dead shared-instance poller, modals, and invite handlers from startup', () => {
	for (const rel of phase2Removed) {
		assert.equal(
			fs.existsSync(path.join(root, rel)),
			false,
			`Expected Phase 2 removed path to stay absent: ${rel}`,
		)
	}

	const appVue = fs.readFileSync(path.join(root, 'apps/app-frontend/src/App.vue'), 'utf8')
	assert.doesNotMatch(
		appVue,
		/useSharedInstanceLockSync|SharedInstanceModals|SharedInstanceInviteHandler|SharedInstanceLockNotice/,
	)

	const localOnly = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/platform/solara-local-only.ts'),
		'utf8',
	)
	assert.match(localOnly, /sharedInstances:\s*false/)
	assert.match(localOnly, /archonHosting:\s*false/)
	assert.match(localOnly, /kyrosNodeFiles:\s*false/)
})

test('Phase 3 wires solara-core Slice A live into the Tauri shell and frontend bridge', () => {
	const appCargo = fs.readFileSync(path.join(root, 'apps/app/Cargo.toml'), 'utf8')
	assert.match(appCargo, /^solara-core\s*=\s*\{\s*workspace\s*=\s*true\s*\}/m)

	const apiMod = fs.readFileSync(path.join(root, 'apps/app/src/api/mod.rs'), 'utf8')
	assert.match(apiMod, /pub mod solara_core;/)

	const mainRs = fs.readFileSync(path.join(root, 'apps/app/src/main.rs'), 'utf8')
	assert.match(mainRs, /\.plugin\(api::solara_core::init\(\)\)/)

	const pluginRs = fs.readFileSync(path.join(root, 'apps/app/src/api/solara_core.rs'), 'utf8')
	assert.match(pluginRs, /solara_core_status/)
	assert.match(pluginRs, /solara_core_recommended_java/)
	assert.match(pluginRs, /solara_core_discover_java_paths/)
	assert.match(pluginRs, /solara_core_probe_java/)
	assert.match(pluginRs, /solara_core_verify_file_sha1/)
	assert.match(pluginRs, /solara_core_verify_file_sha256/)
	assert.match(pluginRs, /solara_core_maven_rel_path/)
	assert.match(pluginRs, /inherited_engine_removed:\s*false/)

	const bridgeTs = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/platform/solara-core.ts'),
		'utf8',
	)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_status/)
	assert.match(bridgeTs, /plugin:solara-core\|solara_core_probe_java/)
})
