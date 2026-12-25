<script setup lang="ts">
import { SearchIcon } from '@modrinth/assets'
import { Button, injectNotificationManager, Input } from '@modrinth/ui'
import { Toggle } from '@/solara-ui'
import { useMutation, useQueryClient } from '@tanstack/vue-query'
import Fuse from 'fuse.js'
import { computed, ref } from 'vue'

import {
	DEFAULT_FEATURE_FLAGS,
	type FeatureFlag,
	useAppSettings,
} from '@/composables/use-app-settings.ts'
import { appSettingsKeys, get as getSettings, set as setSettings } from '@/helpers/settings.ts'

const appSettings = useAppSettings()
const { handleError } = injectNotificationManager()
const queryClient = useQueryClient()
const searchQuery = ref('')
const allFlags = computed(() => Object.keys(DEFAULT_FEATURE_FLAGS) as FeatureFlag[])

const fuse = computed(
	() =>
		new Fuse(allFlags.value, {
			threshold: 0.4,
		}),
)

const filteredFlags = computed(() => {
	if (!searchQuery.value.trim()) {
		return allFlags.value
	}
	return fuse.value.search(searchQuery.value).map((result) => result.item)
})

const flagMutation = useMutation({
	networkMode: 'always',
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	mutationFn: async ({ key, value }: { key: FeatureFlag; value: boolean }) => {
		const current = await getSettings()
		return setSettings({
			...current,
			feature_flags: {
				...current.feature_flags,
				[key]: value,
			},
		})
	},
	onError: handleError,
	onSettled: () => queryClient.invalidateQueries({ queryKey: appSettingsKeys.all }),
})

function setFeatureFlag(key: FeatureFlag, value: boolean) {
	appSettings.featureFlags[key] = value
	flagMutation.mutate({ key, value })
}
</script>
<template>
	<div class="flex flex-col gap-2.5">
		<Input
			v-model="searchQuery"
			type="search"
			:icon="SearchIcon"
			placeholder="Search flags..."
			wrapper-class="w-full"
		/>
		<div v-for="option in filteredFlags" :key="option" class="flex items-center justify-between">
			<div>
				<h2 class="m-0 text-lg font-semibold text-contrast capitalize">
					{{ option.replaceAll('_', ' ') }}
				</h2>
			</div>
			<div class="flex items-center gap-2">
				<Button
					type="quiet"
					:disabled="appSettings.getFeatureFlag(option) === DEFAULT_FEATURE_FLAGS[option]"
					@click="setFeatureFlag(option, DEFAULT_FEATURE_FLAGS[option])"
				>
					Reset to default
				</Button>
				<Toggle
					id="advanced-rendering"
					:model-value="appSettings.getFeatureFlag(option)"
					@update:model-value="() => setFeatureFlag(option, !appSettings.getFeatureFlag(option))"
				/>
			</div>
		</div>
		<p v-if="filteredFlags.length === 0" class="text-center text-secondary">
			No flags found matching "{{ searchQuery }}"
		</p>
	</div>
</template>
