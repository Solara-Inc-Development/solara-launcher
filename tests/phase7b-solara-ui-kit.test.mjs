import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

const solaraUiFiles = [
	'apps/app-frontend/src/solara-ui/index.ts',
	'apps/app-frontend/src/solara-ui/context.ts',
	'apps/app-frontend/src/solara-ui/logger.ts',
	'apps/app-frontend/src/solara-ui/format.ts',
	'apps/app-frontend/src/solara-ui/SolaraAdmonition.vue',
	'apps/app-frontend/src/solara-ui/SolaraBulletDivider.vue',
	'apps/app-frontend/src/solara-ui/SolaraCheckbox.vue',
	'apps/app-frontend/src/solara-ui/SolaraTagItem.vue',
	'apps/app-frontend/src/solara-ui/SolaraToggle.vue',
]

test('Phase 7 Slice 7B provides independent Solara UI kit with zero @modrinth/ui imports', () => {
	for (const rel of solaraUiFiles) {
		const full = path.join(root, rel)
		assert.equal(fs.existsSync(full), true, `Missing Solara UI file: ${rel}`)
		const text = fs.readFileSync(full, 'utf8')
		assert.doesNotMatch(text, /@modrinth\/ui/, `${rel} must not import @modrinth/ui`)
	}
})
