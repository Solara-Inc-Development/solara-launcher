<script lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { ref } from 'vue'

type Status = 'unknown' | 'checking' | 'check-failed' | 'download' | 'installing' | 'ready' | 'playing'

// The setup modal can close while a download or game is running.
const status = ref<Status>('unknown')
const error = ref('')

function reportError(cause: unknown, fallback: string) {
	error.value = typeof cause === 'object' && cause !== null &&
		'message' in cause && typeof cause.message === 'string' ? cause.message : fallback
}

async function checkFiles() {
	status.value = 'checking'
	try {
		status.value = await invoke<boolean>('plugin:solara-core|native_ready') ? 'ready' : 'download'
	} catch (cause) {
		status.value = 'check-failed'
		reportError(cause, 'Could not check the Minecraft Rust files. Reopen the launcher and retry.')
	}
}

async function act() {
	const previous = status.value
	if (previous !== 'check-failed' && previous !== 'ready' && previous !== 'download') return
	error.value = ''
	if (previous === 'check-failed') {
		await checkFiles()
		return
	}

	const playing = previous === 'ready'
	status.value = playing ? 'playing' : 'installing'
	try {
		await invoke(playing ? 'plugin:solara-core|native_play' : 'plugin:solara-core|native_install')
	} catch (cause) {
		reportError(cause, playing ? 'Could not open Minecraft Rust.' : 'Could not finish the download.')
	}
	await checkFiles()
}
</script>

<script setup lang="ts">
import { BoxesIcon, DownloadIcon, PlayIcon, SpinnerIcon } from '@modrinth/assets'
import { Button } from '@/solara-ui'
import { computed, onMounted } from 'vue'

const labels: Record<Status, string> = {
	unknown: 'Checking files…',
	checking: 'Checking files…',
	'check-failed': 'Retry file check',
	download: 'Download',
	installing: 'Downloading…',
	ready: 'Play',
	playing: 'Running…',
}
const busy = computed(() => ['unknown', 'checking', 'installing', 'playing'].includes(status.value))

onMounted(() => {
	if (status.value === 'unknown' || status.value === 'download' || status.value === 'ready') {
		error.value = ''
		void checkFiles()
	}
})
</script>

<template>
	<section class="mt-3.5 rounded-2xl border border-solid border-surface-5 bg-surface-2 p-5" aria-label="Minecraft Rust">
		<div class="flex flex-wrap items-center justify-between gap-4">
			<div class="flex items-center gap-3.5">
				<div class="flex size-11 shrink-0 items-center justify-center rounded-xl border border-solid border-surface-5 bg-surface-3 text-brand">
					<BoxesIcon class="size-5" aria-hidden="true" />
				</div>
				<div class="flex flex-col gap-1">
					<strong class="text-base text-contrast">Minecraft Rust</strong>
					<p class="m-0 text-xs text-secondary">Solara Rust for Java 26.3 · Requires a Minecraft Java account</p>
				</div>
			</div>
			<Button type="colored" color="brand" :disabled="busy" @click="act">
				<SpinnerIcon v-if="busy" class="size-4 animate-spin" aria-hidden="true" />
				<DownloadIcon v-else-if="status === 'download'" class="size-4" aria-hidden="true" />
				<PlayIcon v-else-if="status === 'ready'" class="size-4" aria-hidden="true" />
				{{ labels[status] }}
			</Button>
		</div>
		<p v-if="error" class="mb-0 mt-3 text-sm text-red" role="alert">{{ error }}</p>
		<span v-else class="sr-only" role="status">{{ labels[status] }}</span>
	</section>
</template>
