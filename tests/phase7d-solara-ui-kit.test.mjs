import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

const slice7dFiles = [
	'apps/app-frontend/src/solara-ui/notifications.ts',
	'apps/app-frontend/src/solara-ui/icon-cache.ts',
	'apps/app-frontend/src/solara-ui/loading-state.ts',
	'apps/app-frontend/src/solara-ui/SolaraFullImage.vue',
	'apps/app-frontend/src/solara-ui/SolaraAvatar.vue',
	'apps/app-frontend/src/solara-ui/SolaraLoadingBar.vue',
	'apps/app-frontend/src/solara-ui/SolaraReadyTransition.vue',
]

const migratedSymbols = new Set([
	'Avatar',
	'FullImage',
	'LoadingBar',
	'ReadyTransition',
	'injectIconCache',
	'injectLoadingState',
	'injectNotificationManager',
	'IconCacheContext',
	'LoadingStateProvider',
	'useCachedIcon',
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

test('Phase 7 Slice 7D modules are independent with zero Modrinth imports', () => {
	for (const rel of slice7dFiles) {
		const full = path.join(root, rel)
		assert.equal(fs.existsSync(full), true, `Missing Slice 7D file: ${rel}`)
		const text = fs.readFileSync(full, 'utf8')
		assert.doesNotMatch(text, /@modrinth\/ui/, `${rel} must not import @modrinth/ui`)
		assert.doesNotMatch(text, /@modrinth\/assets/, `${rel} must not import @modrinth/assets`)
		assert.doesNotMatch(
			text,
			/@modrinth\/api-client/,
			`${rel} must not import @modrinth/api-client`,
		)
	}
})

test('apps/app-frontend imports no migrated Slice 7D symbols from @modrinth/ui', () => {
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
		`Slice 7D symbols should come from @/solara-ui:\n${offenders.join('\n')}`,
	)
})
