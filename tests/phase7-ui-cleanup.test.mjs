import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import test from 'node:test'

const root = path.resolve(import.meta.dirname, '..')

const removedUiPaths = [
	'packages/ui/.storybook',
	'packages/ui/wrangler.jsonc',
	'packages/ui/src/utils/profanity-check.ts',
	'packages/ui/src/utils/user-restrictions.ts',
	'packages/ui/src/utils/ace-mode-mcfunction.ts',
	'packages/ui/src/composables/format-money.ts',
	'packages/ui/src/composables/page-leave-safety.ts',
	'packages/ui/src/providers/attribution-moderation.ts',
	'packages/ui/src/components/project/settings/environment/EnvironmentMigration.vue',
	'packages/ui/src/components/project/settings/environment/EnvironmentSelector.vue',
	'packages/ui/src/components/project/settings/environment/ProjectEnvironmentModal.vue',
	'packages/ui/src/components/flows/creation-flow-modal/components/ModpackStage.vue',
	'packages/ui/src/layouts/shared/files-tab/components/upload/FileUploadDropdown.vue',
	'packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmEnvironmentModal.vue',
	'packages/ui/src/layouts/shared/content-tab/components/modals/ConfirmBulkUpdateModal.vue',
	'packages/ui/src/components/base/DropdownSelect.vue',
	'packages/ui/src/components/base/FloatingPanel.vue',
	'packages/ui/src/components/base/AutoBrandIcon.vue',
	'packages/ui/src/components/base/SegmentedControl.vue',
	'packages/ui/src/components/base/ManySelect.vue',
	'packages/ui/src/components/base/ServerNotice.vue',
	'packages/ui/src/components/user/UserAvatar.vue',
]

test('Phase 7 Slice 7A keeps dead Modrinth UI modules and Storybook/Wrangler configs removed', () => {
	for (const rel of removedUiPaths) {
		assert.equal(
			fs.existsSync(path.join(root, rel)),
			false,
			`Expected pruned packages/ui path to stay absent: ${rel}`,
		)
	}
})
