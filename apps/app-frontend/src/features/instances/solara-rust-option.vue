<script lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { ref } from 'vue'

type Status =
	| 'unknown'
	| 'checking'
	| 'check-failed'
	| 'download'
	| 'installing'
	| 'ready'
	| 'playing'

export type SolaraRustInstance = {
	id: string
	name: string
	game_version: string
	created_at: number
	last_played_at?: number | null
}

type NativeProgress = {
	stage: string
	fraction: number | null
	message: string
}

// Keep state across modal reopen so active downloads or sessions stay visible.
const status = ref<Status>('unknown')
const instances = ref<SolaraRustInstance[]>([])
const newInstanceName = ref('')
const activeInstanceId = ref<string | null>(null)
const creating = ref(false)
const progressText = ref('')
const progressPct = ref<number | null>(null)
const error = ref('')
let unlistenProgress: UnlistenFn | null = null

async function ensureProgressListener() {
	if (unlistenProgress) return
	unlistenProgress = await listen<NativeProgress>('solara-core://native-progress', (event) => {
		progressText.value = event.payload.message
		progressPct.value =
			typeof event.payload.fraction === 'number'
				? Math.round(event.payload.fraction * 100)
				: null
	})
}

function reportError(cause: unknown, fallback: string) {
	error.value =
		typeof cause === 'object' &&
		cause !== null &&
		'message' in cause &&
		typeof cause.message === 'string'
			? cause.message
			: fallback
}

async function refresh() {
	status.value = 'checking'
	try {
		const [ready, list] = await Promise.all([
			invoke<boolean>('plugin:solara-core|native_ready'),
			invoke<SolaraRustInstance[]>('plugin:solara-core|native_list_instances'),
		])
		instances.value = list
		status.value = ready ? 'ready' : 'download'
	} catch (cause) {
		status.value = 'check-failed'
		reportError(cause, 'Could not check Solara-Rust files. Reopen the launcher and retry.')
	}
}

async function installForInstance(instanceId: string): Promise<boolean> {
	activeInstanceId.value = instanceId
	status.value = 'installing'
	progressText.value = 'Downloading Solara-Rust v0.2.0…'
	progressPct.value = 0
	error.value = ''
	let ok = false
	try {
		await ensureProgressListener()
		await invoke('plugin:solara-core|native_install')
		ok = true
	} catch (cause) {
		reportError(cause, 'Could not finish installing Solara-Rust.')
	}
	progressText.value = ''
	progressPct.value = null
	activeInstanceId.value = null
	await refresh()
	return ok
}

async function createInstance() {
	const name = newInstanceName.value.trim()
	if (!name || creating.value) return
	creating.value = true
	error.value = ''
	let created: SolaraRustInstance | null = null
	try {
		created = await invoke<SolaraRustInstance>('plugin:solara-core|native_create_instance', { name })
		newInstanceName.value = ''
		await refresh()
	} catch (cause) {
		reportError(cause, 'Could not create Solara-Rust instance.')
	} finally {
		creating.value = false
	}
	if (created && status.value === 'download') {
		await installForInstance(created.id)
	}
}

async function playOrInstallInstance(instanceId: string) {
	if (status.value === 'installing' || status.value === 'playing') return
	if (status.value === 'download' || status.value === 'check-failed') {
		const installed = await installForInstance(instanceId)
		if (!installed || status.value !== 'ready') return
	}
	if (status.value !== 'ready') return
	error.value = ''
	activeInstanceId.value = instanceId
	status.value = 'playing'
	progressText.value = 'Checking Minecraft 26.4.1 files…'
	progressPct.value = null
	try {
		await ensureProgressListener()
		await invoke('plugin:solara-core|native_play_instance', { instanceId })
	} catch (cause) {
		reportError(cause, 'Could not open Solara-Rust instance.')
	}
	progressText.value = ''
	progressPct.value = null
	activeInstanceId.value = null
	await refresh()
}

async function deleteInstance(instanceId: string) {
	error.value = ''
	try {
		await invoke('plugin:solara-core|native_delete_instance', { instanceId })
		await refresh()
	} catch (cause) {
		reportError(cause, 'Could not delete Solara-Rust instance.')
	}
}
</script>

<script setup lang="ts">
import { BoxesIcon, DownloadIcon, PlayIcon, SpinnerIcon, TrashIcon } from '@modrinth/assets'
import { Button, IconButton } from '@/solara-ui'
import { computed, onMounted } from 'vue'

const busy = computed(() => status.value === 'installing' || status.value === 'playing')

function rowLabel(instanceId: string): string {
	if (activeInstanceId.value === instanceId) {
		if (status.value === 'installing') return 'Installing…'
		if (status.value === 'playing') {
			return progressText.value && progressText.value !== 'Starting Solara-Rust…'
				? 'Preparing…'
				: 'Running…'
		}
	}
	if (status.value === 'download') return 'Install & Play'
	return 'Play'
}

onMounted(() => {
	if (status.value === 'unknown' || status.value === 'download' || status.value === 'ready') {
		error.value = ''
		void refresh()
	}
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
					Create an instance first — files download inside your instance when you create or play it.
				</p>
			</div>
		</div>

		<form class="mt-4 flex flex-wrap items-center gap-2.5" @submit.prevent="createInstance">
			<input
				v-model="newInstanceName"
				type="text"
				maxlength="48"
				placeholder="New Solara-Rust instance name"
				aria-label="New Solara-Rust instance name"
				class="min-w-48 flex-1 rounded-xl border border-solid border-surface-5 bg-surface-1 px-3 py-2 text-sm text-contrast placeholder:text-secondary focus:border-brand focus:outline-none"
				:disabled="creating"
			/>
			<Button type="colored" color="brand" native-type="submit" :disabled="creating || !newInstanceName.trim()">
				Create Instance
			</Button>
		</form>

		<ul v-if="instances.length" class="m-0 mt-3 flex list-none flex-col gap-2 p-0">
			<li
				v-for="inst in instances"
				:key="inst.id"
				class="flex flex-col gap-2.5 rounded-xl border border-solid border-surface-5 bg-surface-1 px-3.5 py-2.5"
			>
				<div class="flex items-center justify-between gap-3">
					<div class="flex items-center gap-2">
						<strong class="text-sm text-contrast">{{ inst.name }}</strong>
						<span class="text-xs text-secondary">{{ inst.game_version }}</span>
					</div>
					<div class="flex items-center gap-2">
						<Button
							type="colored"
							color="brand"
							size="sm"
							:disabled="busy || status === 'unknown' || status === 'checking'"
							@click="playOrInstallInstance(inst.id)"
						>
							<SpinnerIcon
								v-if="activeInstanceId === inst.id && busy"
								class="size-3.5 animate-spin"
								aria-hidden="true"
							/>
							<DownloadIcon
								v-else-if="status === 'download'"
								class="size-3.5"
								aria-hidden="true"
							/>
							<PlayIcon v-else class="size-3.5" aria-hidden="true" />
							{{ rowLabel(inst.id) }}
						</Button>
						<IconButton
							type="quiet"
							size="sm"
							:circular="false"
							:disabled="activeInstanceId === inst.id && busy"
							label="Delete instance"
							@click="deleteInstance(inst.id)"
						>
							<TrashIcon class="size-3.5" aria-hidden="true" />
						</IconButton>
					</div>
				</div>

				<div
					v-if="activeInstanceId === inst.id && progressText"
					class="flex flex-col gap-1"
					role="status"
				>
					<div class="flex items-center justify-between gap-2 text-xs text-contrast">
						<span class="truncate">{{ progressText }}</span>
						<span v-if="progressPct !== null" class="shrink-0 font-semibold text-brand">
							{{ progressPct }}%
						</span>
					</div>
					<div class="h-2 overflow-hidden rounded-full bg-surface-4">
						<div
							class="h-full rounded-full bg-brand transition-[width] duration-200"
							:style="{ width: `${progressPct ?? 100}%` }"
						/>
					</div>
				</div>
			</li>
		</ul>

		<p v-if="error" class="mb-0 mt-3 text-sm text-red" role="alert">{{ error }}</p>
	</section>
</template>
