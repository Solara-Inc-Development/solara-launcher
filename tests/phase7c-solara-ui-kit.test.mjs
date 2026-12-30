import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

const slice7cFiles = [
	'apps/app-frontend/src/solara-ui/button-types.ts',
	'apps/app-frontend/src/solara-ui/input-types.ts',
	'apps/app-frontend/src/solara-ui/loaders.ts',
	'apps/app-frontend/src/solara-ui/savable.ts',
	'apps/app-frontend/src/solara-ui/scroll-indicator.ts',
	'apps/app-frontend/src/solara-ui/SolaraAccordion.vue',
	'apps/app-frontend/src/solara-ui/SolaraButton.vue',
	'apps/app-frontend/src/solara-ui/SolaraButtonFrame.vue',
	'apps/app-frontend/src/solara-ui/SolaraButtonLink.vue',
	'apps/app-frontend/src/solara-ui/SolaraIconButton.vue',
	'apps/app-frontend/src/solara-ui/SolaraInput.vue',
	'apps/app-frontend/src/solara-ui/SolaraInputFrame.vue',
]

const migratedSymbols = new Set([
	'Button',
	'ButtonFrame',
	'ButtonLink',
	'IconButton',
	'Input',
	'InputFrame',
	'Accordion',
	'ButtonMenuOption',
	'ButtonMenuLeafOption',
	'useScrollIndicator',
	'useSavable',
	'formatLoaderLabel',
])

function walk(dir) {
	const out = []
	for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
		const full = path.join(dir, entry.name)
		if (entry.isDirectory()) {
			out.push(...walk(full))
		} else if (/\.(ts|tsx|vue)$/.test(entry.name)) {
			out.push(full)
		}
	}
	return out
}

test('Phase 7 Slice 7C primitives are independent with zero Modrinth or es-toolkit imports', () => {
	for (const rel of slice7cFiles) {
		const full = path.join(root, rel)
		assert.equal(fs.existsSync(full), true, `Missing Slice 7C file: ${rel}`)
		const text = fs.readFileSync(full, 'utf8')
		assert.doesNotMatch(text, /@modrinth\/ui/, `${rel} must not import @modrinth/ui`)
		assert.doesNotMatch(text, /@modrinth\/assets/, `${rel} must not import @modrinth/assets`)
		assert.doesNotMatch(
			text,
			/@modrinth\/api-client/,
			`${rel} must not import @modrinth/api-client`,
		)
		assert.doesNotMatch(text, /from ['"]es-toolkit['"]/, `${rel} must not import es-toolkit`)
	}
})

test('apps/app-frontend imports no migrated Slice 7C symbols from @modrinth/ui', () => {
	const srcRoot = path.join(root, 'apps/app-frontend/src')
	const importRe = /import\s+(?:type\s+)?\{([^}]*)\}\s*from\s*['"]@modrinth\/ui['"]/g
	const offenders = []

	for (const file of walk(srcRoot)) {
		const text = fs.readFileSync(file, 'utf8')
		let match
		while ((match = importRe.exec(text))) {
			for (const raw of match[1].split(',')) {
				const clean = raw.replace(/^\s*type\s+/, '').trim().split(/\s+as\s+/)[0].trim()
				if (migratedSymbols.has(clean)) {
					offenders.push(`${path.relative(root, file)}: ${clean}`)
				}
			}
		}
	}

	assert.deepEqual(
		offenders,
		[],
		`Slice 7C symbols should come from @/solara-ui:\n${offenders.join('\n')}`,
	)
})
