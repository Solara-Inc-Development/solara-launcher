<script setup>
import { defineMessages, Slider, useVIntl } from '@modrinth/ui'
import { injectNotificationManager } from '@/solara-ui'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { ref, watch } from 'vue'

import { appSettingsKeys, appSettingsQueryOptions, get, set } from '@/helpers/settings.ts'

import AppDirectorySettings from './app-directory/index.vue'
import ContentStorageSettings from './content-storage.vue'

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const queryClient = useQueryClient()
const settingsQuery = useQuery(appSettingsQueryOptions())

const maxConcurrentDownloads = ref(10)
const maxConcurrentWrites = ref(10)

watch(
	() => settingsQuery.data.value,
	(data) => {
		if (!data) return
		maxConcurrentDownloads.value = data.max_concurrent_downloads
		maxConcurrentWrites.value = data.max_concurrent_writes
	},
	{ immediate: true },
)

const messages = defineMessages({
	maximumConcurrentDownloadsTitle: {
		id: 'app.settings.resource-management.maximum-concurrent-downloads.title',
		defaultMessage: 'Maximum concurrent downloads',
	},
	maximumConcurrentDownloadsDescription: {
		id: 'app.settings.resource-management.maximum-concurrent-downloads.description',
		defaultMessage:
			'The maximum amount of files the launcher can download at the same time. Set this to a lower value if you have a poor internet connection. (Restart required to take effect)',
	},
	maximumConcurrentWritesTitle: {
		id: 'app.settings.resource-management.maximum-concurrent-writes.title',
		defaultMessage: 'Maximum concurrent writes',
	},
	maximumConcurrentWritesDescription: {
		id: 'app.settings.resource-management.maximum-concurrent-writes.description',
		defaultMessage:
			'The maximum amount of files the launcher can write to the disk at once. Set this to a lower value if you are frequently getting I/O errors. (Restart required to take effect)',
	},
})

const limitsMutation = useMutation({
	networkMode: 'always',
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	mutationFn: async (limits) => set({ ...(await get()), ...limits }),
	onError: handleError,
	onSettled: () => queryClient.invalidateQueries({ queryKey: appSettingsKeys.all }),
})

function saveLimits() {
	limitsMutation.mutate({
		max_concurrent_downloads: maxConcurrentDownloads.value,
		max_concurrent_writes: maxConcurrentWrites.value,
	})
}
</script>

<template>
	<div class="flex flex-col gap-6">
		<ContentStorageSettings />
		<AppDirectorySettings />

		<div class="flex flex-col gap-2.5">
			<h2 class="m-0 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.maximumConcurrentDownloadsTitle) }}
			</h2>
			<Slider
				id="max-downloads"
				v-model="maxConcurrentDownloads"
				:min="1"
				:max="10"
				:step="1"
				@update:model-value="saveLimits"
			/>
			<p class="m-0 leading-tight text-secondary">
				{{ formatMessage(messages.maximumConcurrentDownloadsDescription) }}
			</p>
		</div>

		<div class="flex flex-col gap-2.5">
			<h2 class="m-0 text-lg font-semibold text-contrast">
				{{ formatMessage(messages.maximumConcurrentWritesTitle) }}
			</h2>
			<Slider
				id="max-writes"
				v-model="maxConcurrentWrites"
				:min="1"
				:max="50"
				:step="1"
				@update:model-value="saveLimits"
			/>
			<p class="m-0 leading-tight text-secondary">
				{{ formatMessage(messages.maximumConcurrentWritesDescription) }}
			</p>
		</div>
	</div>
</template>
