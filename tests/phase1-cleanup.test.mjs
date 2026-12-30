import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

const removedPaths = [
	'packages/ui/src/components/external_files',
	'packages/ui/src/components/content/ArticleBody.vue',
	'packages/ui/src/components/content/CollectionWidget.vue',
	'packages/ui/src/components/content/ContentListItem.vue',
	'packages/ui/src/components/content/ContentListPanel.vue',
	'packages/ui/src/components/content/PrideCollectionWidget.vue',
	'packages/ui/src/components/content/Rule6Widget.vue',
	'packages/ui/src/components/content/SparkLiveWidget.vue',
	'packages/ui/src/components/content/SparkLiveWidgetEmbed.vue',
	'packages/ui/src/layouts/wrapped/settings/AccountProfileSettings.vue',
	'packages/ui/src/layouts/wrapped/settings/AccountSocialSettings.vue',
	'packages/ui/src/composables/globals.ts',
	'packages/ui/src/layouts/shared/user-profile/components/edit-user-modal.vue',
	'packages/ui/src/layouts/shared/user-profile/components/force-password-reset-modal.vue',
	'packages/ui/src/layouts/shared/user-profile/components/lock-user-modal.vue',
	'packages/ui/src/layouts/shared/user-profile/components/reset-2fa-modal.vue',
	'packages/ui/src/layouts/shared/user-profile/components/restrict-user-modal.vue',
	'packages/ui/src/layouts/shared/user-profile/components/revoke-sessions-modal.vue',
	'packages/assets/illustrations/server-invite-friends.png',
	'packages/api-client/src/modules/labrinth/attribution',
	'packages/api-client/src/modules/labrinth/external-projects',
	'packages/api-client/src/modules/labrinth/globals',
	'packages/api-client/src/modules/labrinth/moderation',
	'packages/api-client/src/modules/paper',
	'packages/api-client/src/modules/purpur',
]

test('dead Modrinth staff, web-only, and unused API modules remain removed', () => {
	for (const rel of removedPaths) {
		assert.equal(
			fs.existsSync(path.join(root, rel)),
			false,
			`Expected removed upstream path to stay absent: ${rel}`,
		)
	}
})

test('desktop client config removes Stripe key and uses Solara HTTP resilience policy', () => {
	const configSrc = fs.readFileSync(path.join(root, 'apps/app-frontend/src/config.ts'), 'utf8')
	assert.doesNotMatch(configSrc, /stripePublishableKey|VITE_STRIPE_PUBLISHABLE_KEY/)

	const clientSrc = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/platform/modrinth-client.ts'),
		'utf8',
	)
	assert.doesNotMatch(clientSrc, /NodeAuthFeature|PanelVersionFeature|nodeAuthState/)
	assert.match(clientSrc, /solara-http-policy/)
	assert.match(clientSrc, /RetryFeature\(createSolaraRetryConfig\(\)\)/)
	assert.match(clientSrc, /timeout:\s*SOLARA_HTTP_TIMEOUT_MS/)

	const policySrc = fs.readFileSync(
		path.join(root, 'apps/app-frontend/src/platform/solara-http-policy.ts'),
		'utf8',
	)
	assert.match(policySrc, /DISABLED_UPSTREAM_HOST = 'disabled\.invalid'/)
	assert.match(policySrc, /SOLARA_HTTP_TIMEOUT_MS = 12_000/)
	assert.match(policySrc, /SOLARA_RETRY_MAX_ATTEMPTS = 2/)
})

test('desktop user-profile layout does not expose upstream staff moderation endpoints', () => {
	const profileSrc = fs.readFileSync(
		path.join(root, 'packages/ui/src/layouts/shared/user-profile/layout.vue'),
		'utf8',
	)
	assert.doesNotMatch(
		profileSrc,
		/moderation_internal|LockUserModal|ForcePasswordResetModal|Reset2faModal|RestrictUserModal|RevokeSessionsModal/,
	)
})
