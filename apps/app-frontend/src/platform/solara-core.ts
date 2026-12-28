import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

export const SOLARA_INSTALL_PROGRESS_EVENT = 'solara-core://install-progress'

export type SolaraLoader = 'vanilla' | 'fabric' | 'quilt' | 'forge' | 'neoforge'

export type SolaraContentKind = 'mod' | 'resource_pack' | 'shader_pack' | 'data_pack'

export interface SolaraContentArtifact {
	file_name: string
	url: string
	kind: SolaraContentKind
	sha1?: string | null
	sha256?: string | null
	size?: number | null
}

export interface SolaraContentInstallResult {
	dest_path: string
	bytes_downloaded: number
	cache_hit: boolean
	verified_sha1: boolean
	verified_sha256: boolean
}

export interface SolaraLegacyMigrationReport {
	legacy_db_path: string
	scanned: number
	imported: number
	skipped_existing: number
	skipped_unsupported: number
	dry_run: boolean
}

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

export interface SolaraInstanceRecord {
	id: string
	name: string
	game_version: string
	loader: SolaraLoader
	loader_version: string | null
	game_dir: string
	java_path: string | null
	memory_min_mb: number
	memory_max_mb: number
	extra_jvm_args: string[]
	icon_path: string | null
	created_at: number
	last_played_at: number | null
	play_time_secs: number
}

export interface NewSolaraInstance {
	id?: string | null
	name: string
	game_version: string
	loader: SolaraLoader
	loader_version?: string | null
	game_dir: string
	java_path?: string | null
	memory_min_mb?: number | null
	memory_max_mb?: number | null
	extra_jvm_args?: string[] | null
	icon_path?: string | null
}

export interface UpdateSolaraInstance {
	name?: string
	game_version?: string
	loader?: SolaraLoader
	loader_version?: string | null
	game_dir?: string
	java_path?: string | null
	memory_min_mb?: number
	memory_max_mb?: number
	extra_jvm_args?: string[]
	icon_path?: string | null
}

export interface SolaraLaunchHistoryEntry {
	id: number
	instance_id: string
	started_at: number
	ended_at: number | null
	exit_code: number | null
	duration_secs: number | null
	version_id: string
}

export interface SolaraStoreStats {
	schema_version: number
	instances_count: number
	launch_runs_count: number
	settings_count: number
	db_path: string
}

export interface SolaraLaunchPreview {
	program: string
	redacted_args: string[]
	working_dir: string
	env_keys: string[]
	natives_extracted: number
}

/**
 * Typed IPC bridge to Solara's independent `packages/solara-core` Rust crate
 * (Slice A: Java probing, hashing, Maven paths;
 *  Slice B: Vanilla, Fabric & Quilt install pipeline with progress events;
 *  Slice C: Direct JVM launch preparation/preview & lean SQLite store).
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

export async function getSolaraStoreStats(dbPath?: string): Promise<SolaraStoreStats> {
	return await invoke<SolaraStoreStats>('plugin:solara-core|solara_core_store_stats', {
		dbPath: dbPath ?? null,
	})
}

export async function listSolaraInstances(dbPath?: string): Promise<SolaraInstanceRecord[]> {
	return await invoke<SolaraInstanceRecord[]>('plugin:solara-core|solara_core_list_instances', {
		dbPath: dbPath ?? null,
	})
}

export async function createSolaraInstance(
	input: NewSolaraInstance,
	dbPath?: string,
): Promise<SolaraInstanceRecord> {
	return await invoke<SolaraInstanceRecord>('plugin:solara-core|solara_core_create_instance', {
		input,
		dbPath: dbPath ?? null,
	})
}

export async function updateSolaraInstance(
	id: string,
	patch: UpdateSolaraInstance,
	dbPath?: string,
): Promise<SolaraInstanceRecord> {
	return await invoke<SolaraInstanceRecord>('plugin:solara-core|solara_core_update_instance', {
		id,
		patch,
		dbPath: dbPath ?? null,
	})
}

export async function deleteSolaraInstance(id: string, dbPath?: string): Promise<boolean> {
	return await invoke<boolean>('plugin:solara-core|solara_core_delete_instance', {
		id,
		dbPath: dbPath ?? null,
	})
}

export async function getSolaraLaunchHistory(
	instanceId: string,
	limit = 20,
	dbPath?: string,
): Promise<SolaraLaunchHistoryEntry[]> {
	return await invoke<SolaraLaunchHistoryEntry[]>(
		'plugin:solara-core|solara_core_launch_history',
		{
			instanceId,
			limit,
			dbPath: dbPath ?? null,
		},
	)
}

export async function previewSolaraLaunch(
	instanceId: string,
	javaExecutable: string,
	options?: { rootDir?: string; dbPath?: string },
): Promise<SolaraLaunchPreview> {
	return await invoke<SolaraLaunchPreview>('plugin:solara-core|solara_core_preview_launch', {
		instanceId,
		javaExecutable,
		rootDir: options?.rootDir ?? null,
		dbPath: options?.dbPath ?? null,
	})
}

export async function listSolaraModloaderMetadata(
	loader: Exclude<SolaraLoader, 'vanilla'>,
	gameVersion: string,
): Promise<SolaraLoaderVersionEntry[]> {
	return await invoke<SolaraLoaderVersionEntry[]>(
		'plugin:solara-core|solara_core_list_modloader_metadata',
		{ loader, gameVersion },
	)
}

export async function installSolaraContent(
	gameDir: string,
	artifact: SolaraContentArtifact,
	maxConcurrency?: number,
): Promise<SolaraContentInstallResult> {
	return await invoke<SolaraContentInstallResult>(
		'plugin:solara-core|solara_core_install_content',
		{
			gameDir,
			artifact,
			maxConcurrency: maxConcurrency ?? null,
		},
	)
}

export async function migrateLegacyInstancesToSolaraStore(options: {
	legacyDbPath: string
	profilesRoot: string
	dryRun?: boolean
	dbPath?: string
}): Promise<SolaraLegacyMigrationReport> {
	return await invoke<SolaraLegacyMigrationReport>(
		'plugin:solara-core|solara_core_migrate_legacy_instances',
		{
			legacyDbPath: options.legacyDbPath,
			profilesRoot: options.profilesRoot,
			dryRun: options.dryRun ?? true,
			dbPath: options.dbPath ?? null,
		},
	)
}

export interface SolaraClientStatus {
	release_repo: string
	default_tag: string
	target_tag: string
	binary_name: string
	archive_name: string | null
	install_dir: string
	binary_path: string | null
	installed: boolean
}

export interface SolaraClientLaunchPreview {
	program: string
	redacted_args: string[]
	working_dir: string
}

export async function getSolaraClientStatus(options?: {
	tag?: string
	rootDir?: string
}): Promise<SolaraClientStatus> {
	return await invoke<SolaraClientStatus>(
		'plugin:solara-core|solara_core_solara_client_status',
		{
			tag: options?.tag ?? null,
			rootDir: options?.rootDir ?? null,
		},
	)
}

export async function previewSolaraClientLaunch(options: {
	tag?: string
	username: string
	uuid: string
	assetsDir?: string
	gameDir?: string
	connect?: string
	serverBin?: string
	menu?: boolean
	rootDir?: string
}): Promise<SolaraClientLaunchPreview> {
	return await invoke<SolaraClientLaunchPreview>(
		'plugin:solara-core|solara_core_preview_solara_client_launch',
		{
			tag: options.tag ?? null,
			username: options.username,
			uuid: options.uuid,
			assetsDir: options.assetsDir ?? null,
			gameDir: options.gameDir ?? null,
			connect: options.connect ?? null,
			serverBin: options.serverBin ?? null,
			menu: options.menu ?? true,
			rootDir: options.rootDir ?? null,
		},
	)
}
