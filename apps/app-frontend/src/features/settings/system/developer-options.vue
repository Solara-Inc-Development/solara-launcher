<script setup lang="ts">
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { computed, onMounted, ref } from 'vue'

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
const { isCheckingUpdates, manualCheckTrigger, downloading, restarting } = appUpdateState
const locked = computed(() => busy.value || isCheckingUpdates.value || downloading.value || restarting.value)

async function readBuild() {
	try {
		build.value = await invoke<BuildStatus>('get_app_update_status')
	} catch {
		error.value = 'Could not read the installed build. Reopen Settings to try again.'
	}
}

type NativeInstance = {
	id: string
	name: string
	game_version: string
	created_at: number
	last_played_at?: number | null
}

const installed = ref(false)
const instances = ref<NativeInstance[]>([])
const newInstanceName = ref('')
const phase = ref<'checking' | 'ready' | 'installing' | 'playing'>('checking')
const nativeError = ref('')
const nativeBusy = computed(() => phase.value !== 'ready')
const nativeLabel = computed(() => {
	switch (phase.value) {
		case 'checking': return 'Checking files…'
		case 'installing': return 'Downloading & verifying…'
		case 'playing': return 'Opening or running…'
		default: return installed.value ? 'Quick Play' : 'Install Solara Rust'
	}
})
async function checkNative() {
	try {
		installed.value = await invoke<boolean>('plugin:solara-core|native_ready')
		instances.value = await invoke<NativeInstance[]>('plugin:solara-core|native_list_instances')
	} catch {
		nativeError.value = 'Could not check local files. Try installing again.'
	} finally {
		phase.value = 'ready'
	}
}

async function nativeAction() {
	if (nativeBusy.value || locked.value) return
	nativeError.value = ''
	const play = installed.value
	phase.value = play ? 'playing' : 'installing'
	busy.value = true
	try {
		await invoke(play ? 'plugin:solara-core|native_play' : 'plugin:solara-core|native_install')
	} catch (cause) {
		nativeError.value = (cause as { message?: string })?.message || 'Could not open Solara. Please retry.'
	} finally {
		await checkNative()
		busy.value = false
	}
}

async function createNativeInstance() {
	const name = newInstanceName.value.trim()
	if (!name || nativeBusy.value || locked.value) return
	nativeError.value = ''
	busy.value = true
	try {
		await invoke<NativeInstance>('plugin:solara-core|native_create_instance', { name })
		newInstanceName.value = ''
		await checkNative()
	} catch (cause) {
		nativeError.value = (cause as { message?: string })?.message || 'Could not create instance.'
	} finally {
		busy.value = false
	}
}

async function playNativeInstance(instanceId: string) {
	if (nativeBusy.value || locked.value || !installed.value) return
	nativeError.value = ''
	phase.value = 'playing'
	busy.value = true
	try {
		await invoke('plugin:solara-core|native_play_instance', { instanceId })
	} catch (cause) {
		nativeError.value = (cause as { message?: string })?.message || 'Could not open instance.'
	} finally {
		await checkNative()
		busy.value = false
	}
}

async function deleteNativeInstance(instanceId: string) {
	if (nativeBusy.value || locked.value) return
	nativeError.value = ''
	busy.value = true
	try {
		await invoke('plugin:solara-core|native_delete_instance', { instanceId })
		await checkNative()
	} catch (cause) {
		nativeError.value = (cause as { message?: string })?.message || 'Could not delete instance.'
	} finally {
		busy.value = false
	}
}

onMounted(async () => {
	await readBuild()
	if (build.value?.alpha) await checkNative()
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
		<div v-if="build?.alpha" class="native-panel">
			<h3>Solara Rust <span class="version">26.3</span></h3>
			<p>Create, install, and launch native Minecraft: Java Edition 26.3 instances right inside Solara Launcher using your licensed account. Assets load directly from your own installation — zero external files redistributed.</p>
			<div class="controls">
				<button type="button" :disabled="locked || nativeBusy" @click="nativeAction">
					{{ nativeLabel }}
				</button>
				<span v-if="installed && !nativeBusy" role="status">Ready to play</span>
			</div>
			<form class="controls" @submit.prevent="createNativeInstance">
				<input
					v-model="newInstanceName"
					type="text"
					maxlength="48"
					placeholder="New instance name (e.g. Survival)"
					aria-label="New Solara Rust instance name"
					class="instance-input"
					:disabled="locked || nativeBusy"
				>
				<button type="submit" :disabled="locked || nativeBusy || !newInstanceName.trim()">
					Create Instance
				</button>
			</form>
			<ul v-if="instances.length" class="instance-list">
				<li v-for="inst in instances" :key="inst.id" class="instance-row">
					<div>
						<strong>{{ inst.name }}</strong>
						<span class="version">{{ inst.game_version }}</span>
					</div>
					<div class="controls">
						<button type="button" :disabled="locked || nativeBusy || !installed" @click="playNativeInstance(inst.id)">
							Play
						</button>
						<button type="button" class="danger-btn" :disabled="locked || nativeBusy" @click="deleteNativeInstance(inst.id)">
							Delete
						</button>
					</div>
				</li>
			</ul>
			<p v-if="nativeError" role="alert">{{ nativeError }}</p>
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
.native-panel { display: grid; gap: .75rem; background: var(--color-bg-raised); padding: 1rem; border-radius: .75rem; }
.native-panel button { background: var(--color-brand); color: var(--color-brand-inverted); }
.native-panel button.danger-btn { background: var(--color-button-bg); color: var(--color-contrast); }
.instance-input { flex: 1; min-width: 12rem; border-radius: .65rem; border: 1px solid var(--color-button-bg); background: var(--color-bg); color: var(--color-contrast); padding: .55rem .75rem; font: inherit; }
.instance-list { list-style: none; margin: 0; padding: 0; display: grid; gap: .5rem; }
.instance-row { display: flex; align-items: center; justify-content: space-between; gap: .75rem; padding: .55rem .75rem; border-radius: .6rem; background: var(--color-bg); }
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
</style>
