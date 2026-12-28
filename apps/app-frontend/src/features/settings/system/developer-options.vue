<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { computed, onMounted, ref } from 'vue'

import {
	getSolaraClientStatus,
	previewSolaraClientLaunch,
	type SolaraClientLaunchPreview,
	type SolaraClientStatus,
} from '@/platform/solara-core'
import { appUpdateState } from '@/providers/app-update'

type BuildStatus = {
	alpha: boolean
	canSwitch: boolean
	currentVersion: string
	stage: string
	progressPercent: number
}

const emit = defineEmits<{ switching: [busy: boolean] }>()
const build = ref<BuildStatus>()
const channel = computed(() => build.value?.alpha ? 'Alpha' : 'Standard')
const busy = ref(false)
const message = ref('')
const error = ref('')
const nativeClient = ref<SolaraClientStatus>()
const nativeClientPreview = ref<SolaraClientLaunchPreview>()
const nativeClientError = ref('')
const { isCheckingUpdates, manualCheckTrigger, downloading, restarting } = appUpdateState
const locked = computed(() => busy.value || isCheckingUpdates.value || downloading.value || restarting.value)

async function readNativeClient() {
	nativeClientError.value = ''
	try {
		nativeClient.value = await getSolaraClientStatus()
	} catch {
		nativeClientError.value = 'Could not read native Solara-Client status.'
	}
}

async function loadNativeClientPreview() {
	nativeClientError.value = ''
	try {
		nativeClientPreview.value = await previewSolaraClientLaunch({
			username: 'SolaraPlayer',
			uuid: '00000000-0000-4000-8000-000000000001',
			menu: true,
		})
	} catch {
		nativeClientError.value = 'Could not build Solara-Client launch preview.'
	}
}

async function readBuild() {
	try {
		build.value = await invoke<BuildStatus>('get_app_update_status')
	} catch {
		error.value = 'Could not read the installed build. Reopen Settings to try again.'
	}
}

onMounted(() => {
	readBuild()
	readNativeClient()
})

async function switchChannel() {
	if (!build.value?.canSwitch || locked.value) return
	const alpha = !build.value.alpha
	busy.value = true
	emit('switching', true)
	error.value = ''
	message.value = 'Checking for a signed build…'
	let unlisten: (() => void) | undefined
	try {
		unlisten = await listen<BuildStatus>('release-channel-progress', ({ payload }) => {
			if (payload.stage === 'downloading') {
				message.value = payload.progressPercent
					? `Downloading ${alpha ? 'Alpha' : 'Standard'} · ${payload.progressPercent}%`
					: 'Downloading the launcher…'
			} else if (payload.stage === 'installing') {
				message.value = 'Verified. Restarting Solara…'
			}
		})
		await invoke('switch_release_channel', { alpha })
		message.value = 'Restarting Solara…'
	} catch (cause) {
		message.value = ''
		error.value = /busy|in progress|active downloads|running Minecraft/i.test(String(cause))
			? 'Close Minecraft and finish any downloads before switching. Then try again.'
			: 'Could not switch channels. Check your connection and try again. Only verified builds can be installed.'
	} finally {
		unlisten?.()
		busy.value = false
		emit('switching', false)
	}
}

async function checkUpdates() {
	if (locked.value || !manualCheckTrigger.value) return
	error.value = ''
	message.value = 'Checking for updates…'
	await manualCheckTrigger.value()
	await readBuild()
	const stage = build.value?.stage
	message.value = stage === 'up-to-date' ? 'You’re up to date.' : ''
	if (stage === 'retry-later' || stage === 'error') error.value = 'Update service unavailable. Try again later.'
}

async function copyBuild() {
	error.value = ''
	message.value = ''
	try {
		await navigator.clipboard.writeText(`Solara Launcher ${build.value?.currentVersion}\nChannel: ${channel.value}\nUpdate state: ${build.value?.stage}`)
		message.value = 'Build info copied.'
	} catch {
		error.value = 'Clipboard unavailable. You can still read the build info above.'
	}
}
</script>

<template>
	<section class="developer-options" aria-label="Release preferences">
		<div class="build-line">
			<span>Installed build</span>
			<strong v-if="build">{{ channel }} <span class="version">{{ build.currentVersion }}</span></strong>
		</div>
		<div class="release-option">
			<div>
				<h3>Alpha releases</h3>
				<p>Try new launcher features and interface changes early. Alpha builds may have bugs.</p>
			</div>
			<button
				type="button" role="switch" aria-label="Alpha releases"
				:aria-checked="build?.alpha ?? false" aria-describedby="restart-hint"
				class="channel-switch" :disabled="locked || !build?.canSwitch" @click="switchChannel"
			><span /></button>
		</div>
		<p id="restart-hint" class="hint">
			<template v-if="build && !build.canSwitch">Channel switching is available in Windows release builds.</template>
			<template v-else>
				<strong>Solara will restart automatically</strong> after it downloads and verifies
				{{ build?.alpha ? 'the Standard build. Switch off to return to the regular interface.' : 'the Alpha build. Switch off anytime to return to Standard.' }}
				Finish your downloads and close Minecraft first.
			</template>
		</p>
		<div class="controls">
			<button type="button" :disabled="locked || !build?.canSwitch || !manualCheckTrigger" @click="checkUpdates">
				{{ isCheckingUpdates ? 'Checking…' : 'Check for updates' }}
			</button>
			<button type="button" :disabled="busy || !build" @click="copyBuild">Copy build info</button>
		</div>
		<p>Build info includes only the version, release channel and update state.</p>
		<p v-if="error" role="alert">{{ error }}</p>
		<p v-else role="status">{{ message }}</p>
		<div class="native-client">
			<div class="build-line">
				<span>Solara-Client (Native Rust)</span>
				<strong v-if="nativeClient">
					{{ nativeClient.target_tag }} · {{ nativeClient.installed ? 'Installed' : 'Not installed' }}
				</strong>
			</div>
			<p v-if="nativeClient">
				Online-mode only · Archive: <code>{{ nativeClient.archive_name ?? 'unsupported platform' }}</code>
			</p>
			<div class="controls">
				<button type="button" @click="readNativeClient">Refresh status</button>
				<button type="button" @click="loadNativeClientPreview">Preview launch args</button>
			</div>
			<p v-if="nativeClientError" role="alert">{{ nativeClientError }}</p>
			<p v-else-if="nativeClientPreview" class="preview-args">
				<code>{{ nativeClientPreview.program }} {{ nativeClientPreview.redacted_args.join(' ') }}</code>
			</p>
		</div>
	</section>
</template>

<style scoped>
.developer-options { max-width: 42rem; display: grid; gap: 1rem; font-size: .875rem; }
.build-line, .release-option, .controls { display: flex; align-items: center; gap: .75rem; }
.build-line, .release-option { justify-content: space-between; }
.build-line { padding-bottom: 1rem; border-bottom: 1px solid var(--color-button-bg); }
.version { font-variant-numeric: tabular-nums; color: var(--color-brand); margin-left: .35rem; }
h3, strong { color: var(--color-contrast); }
h3 { margin: 0 0 .3rem; font-size: 1rem; }
p { margin: 0; line-height: 1.55; font-size: .82rem; }
.hint { padding: .8rem 1rem; border-inline-start: 3px solid var(--color-brand); background: var(--color-bg-raised); }
.controls { flex-wrap: wrap; }
button { background: var(--color-button-bg); color: var(--color-contrast); border: 0; font: inherit; font-weight: 700; cursor: pointer; }
.controls button { border-radius: .65rem; padding: .65rem .9rem; }
button:hover:enabled { filter: brightness(1.15); }
button:focus-visible { outline: 2px solid var(--color-brand); outline-offset: 3px; }
button:disabled { opacity: .55; cursor: default; }
.channel-switch { width: 2.8rem; height: 1.6rem; padding: .2rem; border-radius: 1rem; background: #686d76; flex: none; }
.channel-switch span { display: block; background: white; border-radius: 50%; width: 1.2rem; height: 1.2rem; }
.channel-switch[aria-checked=true] { background: var(--color-brand); }
.channel-switch[aria-checked=true] span { transform: translateX(1.2rem); }
@media (prefers-reduced-motion: no-preference) {
	.channel-switch span { transition: transform 180ms ease; }
	.channel-switch { transition: background-color 180ms ease; }
}
[role=status] { color: var(--color-brand); }
[role=alert] { color: var(--color-red); }
.native-client { display: grid; gap: .7rem; padding-top: 1rem; border-top: 1px solid var(--color-button-bg); }
.preview-args { padding: .6rem .8rem; border-radius: .5rem; background: var(--color-bg-raised); overflow-x: auto; word-break: break-all; }
</style>
