<script setup lang="ts">
import { BoxesIcon, SpinnerIcon } from '@modrinth/assets'
import { Button } from '@/solara-ui'
import { computed, onMounted, ref, watch } from 'vue'

import {
	createSolaraRustInstance,
	ensureSolaraRustLoaded,
	loadSolaraRustVersions,
	solaraRustCreating,
	solaraRustError,
	type SolaraRustInstance,
	solaraRustVersions,
	solaraRustVersionsLoading,
} from './use-solara-rust'

const emit = defineEmits<{
	created: [instance: SolaraRustInstance]
}>()

const newInstanceName = ref('')
const selectedVersion = ref('26.4.1')

const versionOptions = computed(() => {
	if (solaraRustVersions.value.length) {
		return solaraRustVersions.value.map((v) => ({
			version: v.version,
			label: v.codename ? `${v.version} · ${v.codename}` : v.version,
		}))
	}
	return [{ version: '26.4.1', label: '26.4.1' }]
})

watch(
	solaraRustVersions,
	(list) => {
		if (list.length && !list.some((v) => v.version === selectedVersion.value)) {
			selectedVersion.value = list[0].version
		}
	},
	{ immediate: true },
)

async function submitCreate() {
	const created = await createSolaraRustInstance(newInstanceName.value, selectedVersion.value)
	if (created) {
		newInstanceName.value = ''
		emit('created', created)
	}
}

onMounted(() => {
	ensureSolaraRustLoaded()
	solaraRustError.value = ''
	void loadSolaraRustVersions()
})
</script>

<template>
	<section
		class="mt-3.5 rounded-2xl border border-solid border-surface-5 bg-surface-2 p-5"
		aria-label="Solara-Rust"
	>
		<div class="flex items-center gap-3.5">
			<div
				class="flex size-11 shrink-0 items-center justify-center rounded-xl border border-solid border-surface-5 bg-surface-3 text-brand"
			>
				<BoxesIcon class="size-5" aria-hidden="true" />
			</div>
			<div class="flex flex-col gap-1">
				<strong class="text-base text-contrast">Solara-Rust</strong>
				<p class="m-0 text-xs text-secondary">
					Create a dedicated isolated instance — fresh Solara-Rust files download strictly inside
					it and auto-update to the latest build on launch.
				</p>
			</div>
		</div>

		<form class="mt-4 flex flex-wrap items-center gap-2.5" @submit.prevent="submitCreate">
			<input
				v-model="newInstanceName"
				type="text"
				maxlength="48"
				placeholder="Instance name"
				aria-label="Solara-Rust instance name"
				class="min-w-44 flex-1 rounded-xl border border-solid border-surface-5 bg-surface-1 px-3 py-2 text-sm text-contrast placeholder:text-secondary focus:border-brand focus:outline-none"
				:disabled="solaraRustCreating"
			/>
			<select
				v-model="selectedVersion"
				aria-label="Minecraft version"
				class="rounded-xl border border-solid border-surface-5 bg-surface-1 px-3 py-2 text-sm text-contrast focus:border-brand focus:outline-none"
				:disabled="solaraRustCreating || solaraRustVersionsLoading"
			>
				<option v-for="opt in versionOptions" :key="opt.version" :value="opt.version">
					MC {{ opt.label }}
				</option>
			</select>
			<Button
				type="colored"
				color="brand"
				native-type="submit"
				:disabled="solaraRustCreating || !newInstanceName.trim()"
			>
				<SpinnerIcon v-if="solaraRustCreating" class="size-4 animate-spin" aria-hidden="true" />
				<span>{{ solaraRustCreating ? 'Creating…' : 'Create Instance' }}</span>
			</Button>
		</form>

		<p v-if="solaraRustError" class="mb-0 mt-3 text-sm text-red" role="alert">
			{{ solaraRustError }}
		</p>
	</section>
</template>
