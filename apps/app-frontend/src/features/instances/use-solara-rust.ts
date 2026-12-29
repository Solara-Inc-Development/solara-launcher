import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { arch, platform } from '@tauri-apps/plugin-os'
import { computed, ref } from 'vue'

export type SolaraRustStatus =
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

export const showSolaraRust =
	import.meta.env.VITE_SOLARA_RELEASE_CHANNEL === 'alpha' &&
	platform() === 'windows' &&
	arch() === 'x86_64'

export const solaraRustStatus = ref<SolaraRustStatus>('unknown')
export const solaraRustInstances = ref<SolaraRustInstance[]>([])
export const solaraRustActiveId = ref<string | null>(null)
export const solaraRustCreating = ref(false)
export const solaraRustProgressText = ref('')
export const solaraRustProgressPct = ref<number | null>(null)
export const solaraRustError = ref('')
export const solaraRustBusy = computed(
	() => solaraRustStatus.value === 'installing' || solaraRustStatus.value === 'playing',
)

let unlistenProgress: UnlistenFn | null = null
let initialRefreshStarted = false

async function ensureProgressListener() {
	if (unlistenProgress) return
	unlistenProgress = await listen<NativeProgress>('solara-core://native-progress', (event) => {
		solaraRustProgressText.value = event.payload.message
		solaraRustProgressPct.value =
			typeof event.payload.fraction === 'number'
				? Math.round(event.payload.fraction * 100)
				: null
	})
}

function reportError(cause: unknown, fallback: string) {
	solaraRustError.value =
		typeof cause === 'object' &&
		cause !== null &&
		'message' in cause &&
		typeof cause.message === 'string'
			? cause.message
			: fallback
}

export async function refreshSolaraRust() {
	if (!showSolaraRust) return
	solaraRustStatus.value = 'checking'
	try {
		const [ready, list] = await Promise.all([
			invoke<boolean>('plugin:solara-core|native_ready'),
			invoke<SolaraRustInstance[]>('plugin:solara-core|native_list_instances'),
		])
		solaraRustInstances.value = list
		solaraRustStatus.value = ready ? 'ready' : 'download'
	} catch (cause) {
		solaraRustStatus.value = 'check-failed'
		reportError(cause, 'Could not check Solara-Rust files. Reopen the launcher and retry.')
	}
}

export function ensureSolaraRustLoaded() {
	if (!showSolaraRust || initialRefreshStarted) return
	initialRefreshStarted = true
	void refreshSolaraRust()
}

async function installForInstance(instanceId: string): Promise<boolean> {
	solaraRustActiveId.value = instanceId
	solaraRustStatus.value = 'installing'
	solaraRustProgressText.value = 'Downloading Solara-Rust v0.2.0…'
	solaraRustProgressPct.value = 0
	solaraRustError.value = ''
	let ok = false
	try {
		await ensureProgressListener()
		await invoke('plugin:solara-core|native_install')
		ok = true
	} catch (cause) {
		reportError(cause, 'Could not finish installing Solara-Rust.')
	}
	solaraRustProgressText.value = ''
	solaraRustProgressPct.value = null
	solaraRustActiveId.value = null
	await refreshSolaraRust()
	return ok
}

export async function createSolaraRustInstance(rawName: string): Promise<SolaraRustInstance | null> {
	const name = rawName.trim()
	if (!name || solaraRustCreating.value) return null
	solaraRustCreating.value = true
	solaraRustError.value = ''
	let created: SolaraRustInstance | null = null
	try {
		created = await invoke<SolaraRustInstance>('plugin:solara-core|native_create_instance', { name })
		await refreshSolaraRust()
	} catch (cause) {
		reportError(cause, 'Could not create Solara-Rust instance.')
	} finally {
		solaraRustCreating.value = false
	}
	if (created && solaraRustStatus.value === 'download') {
		await installForInstance(created.id)
	}
	return created
}

export async function playOrInstallSolaraRustInstance(instanceId: string) {
	if (solaraRustStatus.value === 'installing' || solaraRustStatus.value === 'playing') return
	if (solaraRustStatus.value === 'download' || solaraRustStatus.value === 'check-failed') {
		const installed = await installForInstance(instanceId)
		if (!installed || solaraRustStatus.value !== 'ready') return
	}
	if (solaraRustStatus.value !== 'ready') return
	solaraRustError.value = ''
	solaraRustActiveId.value = instanceId
	solaraRustStatus.value = 'playing'
	solaraRustProgressText.value = 'Checking Minecraft 26.4.1 files…'
	solaraRustProgressPct.value = null
	try {
		await ensureProgressListener()
		await invoke('plugin:solara-core|native_play_instance', { instanceId })
	} catch (cause) {
		reportError(cause, 'Could not open Solara-Rust instance.')
	}
	solaraRustProgressText.value = ''
	solaraRustProgressPct.value = null
	solaraRustActiveId.value = null
	await refreshSolaraRust()
}

export async function deleteSolaraRustInstance(instanceId: string) {
	solaraRustError.value = ''
	try {
		await invoke('plugin:solara-core|native_delete_instance', { instanceId })
		await refreshSolaraRust()
	} catch (cause) {
		reportError(cause, 'Could not delete Solara-Rust instance.')
	}
}

export function solaraRustRowLabel(instanceId: string): string {
	if (solaraRustActiveId.value === instanceId) {
		if (solaraRustStatus.value === 'installing') return 'Installing…'
		if (solaraRustStatus.value === 'playing') {
			return solaraRustProgressText.value &&
				solaraRustProgressText.value !== 'Starting Solara-Rust…'
				? 'Preparing…'
				: 'Running…'
		}
	}
	if (solaraRustStatus.value === 'download') return 'Install & Play'
	return 'Play'
}
