import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const source = (path) => readFileSync(new URL('../' + path, import.meta.url), 'utf8')

test('the Minecraft Rust card can invoke its three commands from the local main window', () => {
	const card = source('apps/app-frontend/src/features/instances/minecraft-rust-option.vue')
	const commands = [...card.matchAll(/plugin:solara-core\|(native_\w+)/g)].map((match) => match[1])
	assert.deepEqual([...new Set(commands)].sort(), ['native_install', 'native_play', 'native_ready'])

	const build = source('apps/app/build.rs')
	const plugin = build.match(/"solara-core",\s*InlinedPlugin::new\(\)\.commands\(&\[([^\]]+)\]/)
	assert.ok(plugin, 'Declare the commands in the desktop plugin manifest')
	const capability = JSON.parse(source('apps/app/capabilities/plugins.json'))
	assert.equal(capability.local, true)
	assert.deepEqual(capability.windows, ['main'])
	const config = JSON.parse(source('apps/app/tauri.conf.json'))
	assert.ok(config.app.security.capabilities.includes(capability.identifier))

	for (const command of commands) {
		assert.ok(plugin[1].includes(JSON.stringify(command)))
		assert.ok(capability.permissions.includes('solara-core:allow-' + command.replaceAll('_', '-')))
	}
})
