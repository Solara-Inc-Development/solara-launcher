import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { arch, platform } from '@tauri-apps/plugin-os'
import { computed, ref } from 'vue'

import { openPath } from '@/helpers/utils.js'

export type SolaraRustStatus =
	| 'unknown'
	| 'checking'
	| 'check-failed'
	| 'ready'
	| 'installing'
	| 'playing'

export type SolaraRustInstance = {
	id: string
	name: string
	game_version: string
	installed_build?: string | null
	created_at: number
	last_played_at?: number | null
}

export type SolaraRustVersionInfo = {
	version: string
	codename: string
	protocol: number
	latest_build: string
	builds: string[]
}

export type InstalledRuntimeMeta = {
	game_version: string
	build: string
	platform: string
	archive_filename: string
	archive_sha256: string
	client_binary: string
	client_sha256: string
	prepare_binary?: string | null
	prepare_sha256?: string | null
	has_prepare_metadata: boolean
	updated_at: number
}

export type SolaraRustFileEntry = {
	name: string
	is_dir: boolean
	size: number
}

export type SolaraRustInstanceDetails = {
	instance: SolaraRustInstance
	instance_dir: string
	installed: InstalledRuntimeMeta | null
	bundle_ready: boolean
	files: SolaraRustFileEntry[]
}

export type SolaraRustLogLine = {
	instance_id: string
	stream: string
	line: string
	timestamp: number
}

type NativeProgress = {
	stage: string
	fraction: number | null
	message: string
	instance_id?: string | null
}

const MAX_LOG_LINES = 2000

export const showSolaraRust =
	import.meta.env.VITE_SOLARA_RELEASE_CHANNEL === 'alpha' &&
	platform() === 'windows' &&
	arch() === 'x86_64'

export const solaraRustStatus = ref<SolaraRustStatus>('unknown')
export const solaraRustInstances = ref<SolaraRustInstance[]>([])
export const solaraRustVersions = ref<SolaraRustVersionInfo[]>([])
export const solaraRustVersionsLoading = ref(false)
export const solaraRustActiveId = ref<string | null>(null)
export const solaraRustCreating = ref(false)
export const solaraRustProgressText = ref('')
export const solaraRustProgressPct = ref<number | null>(null)
export const solaraRustError = ref('')
export const solaraRustLogsByInstance = ref<Record<string, SolaraRustLogLine[]>>({})
export const solaraRustBusy = computed(
	() => solaraRustStatus.value === 'installing' || solaraRustStatus.value === 'playing',
)

let unlistenProgress: UnlistenFn | null = null
let unlistenLogs: UnlistenFn | null = null
let initialRefreshStarted = false

async function ensureListeners() {
	if (!unlistenProgress) {
		unlistenProgress = await listen<NativeProgress>('solara-core://native-progress', (event) => {
			if (event.payload.instance_id) {
				solaraRustActiveId.value = event.payload.instance_id
			}
			solaraRustProgressText.value = event.payload.message
			solaraRustProgressPct.value =
				typeof event.payload.fraction === 'number'
					? Math.round(event.payload.fraction * 100)
					: null
		})
	}
	if (!unlistenLogs) {
		unlistenLogs = await listen<SolaraRustLogLine>('solara-core://native-log', (event) => {
			const entry = event.payload
			const existing = solaraRustLogsByInstance.value[entry.instance_id] ?? []
			const next = [...existing, entry]
			if (next.length > MAX_LOG_LINES) {
				next.splice(0, next.length - MAX_LOG_LINES)
			}
			solaraRustLogsByInstance.value = {
				...solaraRustLogsByInstance.value,
				[entry.instance_id]: next,
			}
		})
	}
}

function reportError(cause: unknown, fallback: string) {
	solaraRustError.value =
		typeof cause === 'object' &&
		cause !== null &&
		'message' in cause &&
		typeof cause.message === 'string'
			? cause.message
			: typeof cause === 'string' && cause.trim()
				? cause
				: fallback
}

export function clearSolaraRustLogs(instanceId: string) {
	const next = { ...solaraRustLogsByInstance.value }
	delete next[instanceId]
	solaraRustLogsByInstance.value = next
}

export async function loadSolaraRustVersions() {
	if (!showSolaraRust) return
	solaraRustVersionsLoading.value = true
	try {
		const versions = await invoke<SolaraRustVersionInfo[]>(
			'plugin:solara-core|native_list_versions',
		)
		solaraRustVersions.value = versions
	} catch {
		// Leave any previously loaded versions in place so offline UI still works.
	} finally {
		solaraRustVersionsLoading.value = false
	}
}

export async function refreshSolaraRust() {
	if (!showSolaraRust) return
	if (solaraRustStatus.value !== 'installing' && solaraRustStatus.value !== 'playing') {
		solaraRustStatus.value = 'checking'
	}
	try {
		const list = await invoke<SolaraRustInstance[]>('plugin:solara-core|native_list_instances')
		solaraRustInstances.value = list
		if (solaraRustStatus.value !== 'installing' && solaraRustStatus.value !== 'playing') {
			solaraRustStatus.value = 'ready'
		}
	} catch (cause) {
		if (solaraRustStatus.value !== 'installing' && solaraRustStatus.value !== 'playing') {
			solaraRustStatus.value = 'check-failed'
		}
		reportError(cause, 'Could not load Solara-Rust instances. Reopen the launcher and retry.')
	}
}

export function ensureSolaraRustLoaded() {
	if (!showSolaraRust || initialRefreshStarted) return
	initialRefreshStarted = true
	void refreshSolaraRust()
	void loadSolaraRustVersions()
}

export async function fetchSolaraRustInstanceDetails(
	instanceId: string,
): Promise<SolaraRustInstanceDetails | null> {
	try {
		return await invoke<SolaraRustInstanceDetails>('plugin:solara-core|native_get_instance', {
			instanceId,
		})
	} catch (cause) {
		reportError(cause, 'Could not load Solara-Rust instance details.')
		return null
	}
}

/**
 * Installs or updates strictly THIS instance's own isolated runtime bundle.
 * When `forceFresh` is true (always used on creation of a new instance), fresh files are
 * downloaded from rust.solara-inc.in/v1/ into this instance's own `runtime/bundle/`.
 */
export async function installOrUpdateSolaraRustInstance(
	instanceId: string,
	forceFresh = false,
): Promise<boolean> {
	if (solaraRustBusy.value) return false
	solaraRustActiveId.value = instanceId
	solaraRustStatus.value = 'installing'
	solaraRustProgressText.value = 'Checking latest Solara-Rust build…'
	solaraRustProgressPct.value = 0
	solaraRustError.value = ''
	let ok = false
	try {
		await ensureListeners()
		await invoke<InstalledRuntimeMeta>('plugin:solara-core|native_install_instance', {
			instanceId,
			forceFresh,
		})
		ok = true
	} catch (cause) {
		reportError(cause, 'Could not download Solara-Rust files for this instance.')
	}
	solaraRustProgressText.value = ''
	solaraRustProgressPct.value = null
	solaraRustActiveId.value = null
	solaraRustStatus.value = 'ready'
	await refreshSolaraRust()
	return ok
}

/**
 * Creates a new isolated Solara-Rust instance and triggers a fresh download of the latest
 * build for `gameVersion` strictly inside that new instance (never reusing another instance's files).
 */
export async function createSolaraRustInstance(
	rawName: string,
	gameVersion?: string,
	options?: { skipAutoDownload?: boolean },
): Promise<SolaraRustInstance | null> {
	const name = rawName.trim()
	if (!name || solaraRustCreating.value) return null
	solaraRustCreating.value = true
	solaraRustError.value = ''
	let created: SolaraRustInstance | null = null
	try {
		created = await invoke<SolaraRustInstance>('plugin:solara-core|native_create_instance', {
			name,
			gameVersion: gameVersion?.trim() || null,
		})
		await refreshSolaraRust()
	} catch (cause) {
		reportError(cause, 'Could not create Solara-Rust instance.')
	} finally {
		solaraRustCreating.value = false
	}
	if (created && !options?.skipAutoDownload) {
		void installOrUpdateSolaraRustInstance(created.id, true)
	}
	return created
}

/**
 * Updates an instance's name and/or Minecraft version. Build is strictly auto-managed and
 * cannot be overridden by the user.
 */
export async function updateSolaraRustInstance(
	instanceId: string,
	patch: { name?: string; game_version?: string },
): Promise<SolaraRustInstance | null> {
	solaraRustError.value = ''
	try {
		const updated = await invoke<SolaraRustInstance>('plugin:solara-core|native_update_instance', {
			instanceId,
			name: patch.name ?? null,
			gameVersion: patch.game_version ?? null,
		})
		await refreshSolaraRust()
		return updated
	} catch (cause) {
		reportError(cause, 'Could not update Solara-Rust instance settings.')
		return null
	}
}

/**
 * Launches the given instance. The Rust core automatically checks `rust.solara-inc.in/v1/`
 * and updates this instance to the latest build for its selected Minecraft version before starting.
 */
export async function playOrInstallSolaraRustInstance(instanceId: string) {
	if (solaraRustBusy.value) return
	solaraRustError.value = ''
	solaraRustActiveId.value = instanceId
	solaraRustStatus.value = 'playing'
	solaraRustProgressText.value = 'Checking latest build for this version…'
	solaraRustProgressPct.value = null
	try {
		await ensureListeners()
		await invoke('plugin:solara-core|native_play_instance', { instanceId })
	} catch (cause) {
		reportError(cause, 'Could not launch Solara-Rust instance.')
	}
	solaraRustProgressText.value = ''
	solaraRustProgressPct.value = null
	solaraRustActiveId.value = null
	solaraRustStatus.value = 'ready'
	await refreshSolaraRust()
}

export async function openSolaraRustFolder(instanceId: string, subdir?: string) {
	solaraRustError.value = ''
	try {
		const details = await fetchSolaraRustInstanceDetails(instanceId)
		if (!details) return
		const sep = details.instance_dir.includes('\\') ? '\\' : '/'
		const target = subdir ? `${details.instance_dir}${sep}${subdir}` : details.instance_dir
		await openPath(target)
	} catch (cause) {
		reportError(cause, 'Could not open instance folder.')
	}
}

export async function deleteSolaraRustInstance(instanceId: string): Promise<boolean> {
	solaraRustError.value = ''
	try {
		const deleted = await invoke<boolean>('plugin:solara-core|native_delete_instance', {
			instanceId,
		})
		clearSolaraRustLogs(instanceId)
		await refreshSolaraRust()
		return deleted
	} catch (cause) {
		reportError(cause, 'Could not delete Solara-Rust instance.')
		return false
	}
}

export function solaraRustRowLabel(instanceId: string): string {
	if (solaraRustActiveId.value === instanceId) {
		if (solaraRustStatus.value === 'installing') return 'Installing…'
		if (solaraRustStatus.value === 'playing') {
			return solaraRustProgressText.value &&
				!solaraRustProgressText.value.startsWith('Starting Solara-Rust')
				? 'Updating…'
				: 'Running…'
		}
	}
	return 'Play'
}
