import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')
const read = (rel) => fs.readFileSync(path.join(root, rel), 'utf8')

test('Main AppSettingsModal adapts to White/light theme without hardcoded OLED black backgrounds', () => {
	const src = read('apps/app-frontend/src/features/settings/app-settings-modal/index.vue')
	assert.doesNotMatch(src, /background:\s*#000000/i)
	assert.doesNotMatch(src, /background:\s*#06080c/i)
	assert.doesNotMatch(src, /rgba\(\s*6\s*,\s*8\s*,\s*12/)
	assert.doesNotMatch(src, /rgba\(\s*255\s*,\s*255\s*,\s*255/)
	assert.doesNotMatch(src, /hover:bg-white\/10/)
	assert.match(src, /background:\s*var\(--color-bg\)/)
	assert.match(src, /background:\s*color-mix\(in srgb, var\(--surface-2\)/)
	// Vue drops the trailing selector if only the ancestor is inside :global().
	assert.match(src, /^\.light-mode\s+\.solara-app-settings-shell\s*\{/m)
	assert.doesNotMatch(src, /:global\(\.light-mode\)\s+\.solara-app-settings-shell/)
})

test('Shell sidebar, project header, window settings, and update modal use theme-aware surfaces', () => {
	const sidebar = read('apps/app-frontend/src/app/shell/sidebar/index.vue')
	assert.doesNotMatch(sidebar, /background:\s*#000000/i)
	assert.doesNotMatch(sidebar, /border-white\/\[0\.06\]/)

	const projectPage = read('apps/app-frontend/src/pages/project/Index.vue')
	assert.doesNotMatch(projectPage, /bg-\[#000000\]\/95/)
	assert.doesNotMatch(projectPage, /rgba\(\s*255\s*,\s*255\s*,\s*255\s*,\s*0\.06\s*\)/)

	const windowSettings = read(
		'apps/app-frontend/src/features/settings/instance-defaults/window-settings.vue',
	)
	assert.doesNotMatch(windowSettings, /bg-white\/5/)

	const updateModal = read('apps/app-frontend/src/features/updates/new-update-modal/index.vue')
	assert.doesNotMatch(updateModal, /border-white\/10/)
})

test('Weak-internet login cancellation, stage feedback, and timeout safeguards are wired end-to-end', () => {
	const buildRs = read('apps/app/build.rs')
	assert.match(buildRs, /"cancel_login"/)

	const authRs = read('apps/app/src/api/auth.rs')
	assert.match(authRs, /pub async fn cancel_login/)
	assert.match(authRs, /solara-auth-status/)

	const authHelper = read('apps/app-frontend/src/helpers/auth.js')
	assert.match(authHelper, /export async function cancel_login/)
	assert.match(authHelper, /plugin:auth\|cancel_login/)

	const mcComposable = read(
		'apps/app-frontend/src/features/minecraft-accounts/use-minecraft-accounts.ts',
	)
	assert.match(mcComposable, /solara-auth-status/)
	assert.match(mcComposable, /cancelLogin/)
	assert.match(mcComposable, /minecraft_auth_cancelled/)

	const skinsPage = read('apps/app-frontend/src/pages/Skins.vue')
	assert.doesNotMatch(skinsPage, /setInterval\(\s*checkUserChanges\s*,\s*250\s*\)/)

	const authErrors = read(
		'apps/app-frontend/src/components/ui/minecraft-auth-error-modal/minecraft-auth-errors.ts',
	)
	assert.match(authErrors, /minecraft_auth_timeout/)

	const newsQueries = read('apps/app-frontend/src/features/news/queries.ts')
	assert.match(newsQueries, /new AbortController\(\)/)

	const tauriClient = read('packages/api-client/src/platform/tauri.ts')
	assert.match(tauriClient, /new AbortController\(\)/)
	assert.match(tauriClient, /signal:\s*controller\.signal/)
})

test('Home page includes Jump Back In and Quick Launchpad between Welcome Hero and News/Updates', () => {
	const home = read('apps/app-frontend/src/pages/Index.vue')
	const template = home.slice(home.indexOf('<template>'))
	const welcomeIdx = template.indexOf('Welcome Back,')
	const jumpBackInIdx = template.indexOf('Jump Back In')
	const launchpadIdx = template.indexOf('solara-launchpad-tile')
	const newsIdx = template.indexOf('All News from Solara')
	assert.ok(welcomeIdx > 0, 'Welcome hero must exist')
	assert.ok(jumpBackInIdx > welcomeIdx, 'Jump Back In must appear below Welcome hero')
	assert.ok(launchpadIdx > jumpBackInIdx, 'Quick Launchpad must appear below Jump Back In')
	assert.ok(newsIdx > launchpadIdx, 'News section must appear below Quick Launchpad')
})
