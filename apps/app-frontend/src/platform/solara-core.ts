import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

export const SOLARA_INSTALL_PROGRESS_EVENT = 'solara-core://install-progress'

export type SolaraLoader = 'vanilla' | 'fabric' | 'quilt'

export type SolaraInstallStage =
	| 'manifest'
	| 'version_json'
	| 'loader_profile'
	| 'client_jar'
	| 'libraries'
	| 'assets'
	| 'complete'

export interface SolaraCoreStatus {
	crate_version: string
	wired_modules: string[]
	inherited_engine_removed: boolean
	user_agent: string
}

export interface SolaraJavaRuntime {
	path: string
	version: string
	major_version: number
	architecture: string
	vendor: string | null
}

export interface SolaraVersionSummary {
	id: string
	type: string
	url: string
	time: string
	releaseTime: string
	sha1: string
}

export interface SolaraVersionManifest {
	latest: { release: string; snapshot: string }
	versions: SolaraVersionSummary[]
}

export interface SolaraLoaderVersionEntry {
	version: string
	stable: boolean
}

export interface SolaraInstallProgress {
	stage: SolaraInstallStage
	completed: number
	total: number
	bytes_downloaded: number
	message: string
}

export interface SolaraInstallSummary {
	version_id: string
	base_version_id: string
	loader: string
	main_class: string
	java_major: number
	libraries_count: number
	libraries_downloaded: number
	assets_unique: number
	assets_downloaded: number
	bytes_downloaded: number
	client_jar_path: string
	cached_metadata: boolean
}

export interface SolaraInstallOptions {
	gameVersion: string
	loader: SolaraLoader
	loaderVersion?: string
	rootDir?: string
	maxConcurrency?: number
	forceRefreshMetadata?: boolean
}

/**
 * Typed IPC bridge to Solara's independent `packages/solara-core` Rust crate
 * (Phase 3 Slice A: Java discovery/probing, file hashing, Maven paths;
 *  Phase 4 Slice B: Vanilla, Fabric & Quilt install pipeline with progress events).
 */
export async function getSolaraCoreStatus(): Promise<SolaraCoreStatus> {
	return await invoke<SolaraCoreStatus>('plugin:solara-core|solara_core_status')
}

export async function getSolaraRecommendedJava(minecraftVersion: string): Promise<number> {
	return await invoke<number>('plugin:solara-core|solara_core_recommended_java', {
		minecraftVersion,
	})
}

export async function discoverSolaraJavaPaths(managedJavaDir?: string): Promise<string[]> {
	return await invoke<string[]>('plugin:solara-core|solara_core_discover_java_paths', {
		managedJavaDir: managedJavaDir ?? null,
	})
}

export async function probeSolaraJava(path: string): Promise<SolaraJavaRuntime> {
	return await invoke<SolaraJavaRuntime>('plugin:solara-core|solara_core_probe_java', { path })
}

export async function verifyFileSha1(path: string, expectedSha1: string): Promise<boolean> {
	return await invoke<boolean>('plugin:solara-core|solara_core_verify_file_sha1', {
		path,
		expectedSha1,
	})
}

export async function verifyFileSha256(path: string, expectedSha256: string): Promise<boolean> {
	return await invoke<boolean>('plugin:solara-core|solara_core_verify_file_sha256', {
		path,
		expectedSha256,
	})
}

export async function mavenCoordinateToRelPath(coordinate: string): Promise<string> {
	return await invoke<string>('plugin:solara-core|solara_core_maven_rel_path', { coordinate })
}

export async function listSolaraMcVersions(options?: {
	releaseOnly?: boolean
	forceRefresh?: boolean
	rootDir?: string
}): Promise<SolaraVersionManifest> {
	return await invoke<SolaraVersionManifest>('plugin:solara-core|solara_core_list_mc_versions', {
		releaseOnly: options?.releaseOnly ?? false,
		forceRefresh: options?.forceRefresh ?? false,
		rootDir: options?.rootDir ?? null,
	})
}

export async function listSolaraLoaderVersions(
	loader: Exclude<SolaraLoader, 'vanilla'>,
	gameVersion: string,
): Promise<SolaraLoaderVersionEntry[]> {
	return await invoke<SolaraLoaderVersionEntry[]>(
		'plugin:solara-core|solara_core_list_loader_versions',
		{
			loader,
			gameVersion,
		},
	)
}

export async function installSolaraProfile(
	options: SolaraInstallOptions,
): Promise<SolaraInstallSummary> {
	return await invoke<SolaraInstallSummary>('plugin:solara-core|solara_core_install_profile', {
		gameVersion: options.gameVersion,
		loader: options.loader,
		loaderVersion: options.loaderVersion ?? null,
		rootDir: options.rootDir ?? null,
		maxConcurrency: options.maxConcurrency ?? null,
		forceRefreshMetadata: options.forceRefreshMetadata ?? false,
	})
}

export async function onSolaraInstallProgress(
	handler: (progress: SolaraInstallProgress) => void,
): Promise<UnlistenFn> {
	return await listen<SolaraInstallProgress>(SOLARA_INSTALL_PROGRESS_EVENT, (event) => {
		handler(event.payload)
	})
}
