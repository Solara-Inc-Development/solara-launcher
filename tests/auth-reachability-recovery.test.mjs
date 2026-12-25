import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

test('Auth server unreachable banner auto-recovers quickly when Mojang becomes reachable', () => {
	const composable = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/composables/use-auth-server-reachability.ts'),
		'utf8',
	)
	assert.match(composable, /AUTH_UNREACHABLE_POLL_INTERVAL_MS\s*=\s*10\s*\*\s*1000/)
	assert.match(composable, /AUTH_REACHABLE_POLL_INTERVAL_MS\s*=\s*5\s*\*\s*60\s*\*\s*1000/)
	assert.match(composable, /getAuthReachabilityRefetchInterval/)
	assert.match(composable, /refetchOnWindowFocus:\s*'always'/)
	assert.match(composable, /refetchOnReconnect:\s*'always'/)
	assert.match(composable, /window\.addEventListener\('online',\s*handleOnline\)/)
	assert.match(composable, /document\.addEventListener\('visibilitychange',\s*handleVisibilityChange\)/)
	assert.match(composable, /window\.removeEventListener\('online',\s*handleOnline\)/)
	assert.match(composable, /document\.removeEventListener\('visibilitychange',\s*handleVisibilityChange\)/)

	const appVue = fs.readFileSync(path.join(root, 'apps/app-frontend/src/App.vue'), 'utf8')
	assert.match(appVue, /useAuthServerReachability\(\{\s*listenToWindowEvents:\s*true\s*\}\)/)
	assert.match(appVue, /@click="recheckAuthReachability"/)
	assert.doesNotMatch(appVue, /refetchOnWindowFocus:\s*false/)

	const skinsVue = fs.readFileSync(path.join(root, 'apps/app-frontend/src/pages/Skins.vue'), 'utf8')
	assert.match(skinsVue, /useAuthServerReachability\(\{\s*listenToWindowEvents:\s*false\s*\}\)/)
	assert.match(skinsVue, /authServerUnreachable\.value/)
})

test('Modpacks without their own banner do not get an auto-added fallback banner', () => {
	const modpackPage = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/features/modpack-installer/ModPackInstallerPage.vue'),
		'utf8',
	)
	assert.doesNotMatch(modpackPage, /fallback-cover/)
	assert.doesNotMatch(modpackPage, /from '@\/features\/home\/scenes'/)
	assert.doesNotMatch(modpackPage, /covers\[index % covers\.length\]/)

	const cfDetailPage = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/features/modpack-installer/CurseForgePackPage.vue'),
		'utf8',
	)
	assert.doesNotMatch(cfDetailPage, /fallback-cover/)
	assert.doesNotMatch(cfDetailPage, /\.\.\/home\/canyon\.png/)
})

test('Inner pages do not render Harbour skyline layer behind cards or skeletons', () => {
	const appVue = fs.readFileSync(path.join(root, 'apps/app-frontend/src/App.vue'), 'utf8')
	assert.doesNotMatch(appVue, /<Harbour\b|features\/home\/Harbour\.vue/)
	assert.equal(
		fs.existsSync(path.join(root, 'apps/app-frontend/src/features/home/Harbour.vue')),
		false,
	)
})

test('Create instance modal uses uniform panel spacing, new pixel art, and non-conflicting transitions', () => {
	const customStage = fs.readFileSync(
		path.join(
			root,
			'packages/ui/src/components/flows/creation-flow-modal/components/CustomSetupStage.vue',
		),
		'utf8',
	)
	assert.match(customStage, /hideLoaderChips"[\s\S]{0,120}rounded-2xl border border-solid border-surface-5 bg-surface-2 p-4/)
	assert.doesNotMatch(customStage, /solara-loader-card[^"]*transition-all/)

	const landscapes = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/assets/stylesheets/landscapes.scss'),
		'utf8',
	)
	assert.match(landscapes, /--sky-aurora:\s*url\('\.\.\/\.\.\/features\/home\/aurora\.png'\)/)
	assert.match(landscapes, /background:\s*var\(--sky-aurora\)/)
	assert.match(landscapes, /&:has\(\.solara-setup-card,\s*\.solara-loader-card\)/)

	const interaction = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/assets/stylesheets/interaction.scss'),
		'utf8',
	)
	assert.doesNotMatch(interaction, /animation:\s*buoy/)
})
