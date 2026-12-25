import { invoke } from '@tauri-apps/api/core'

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

/**
 * Typed IPC bridge to Solara's independent `packages/solara-core` Rust crate
 * (Phase 3 Slice A: Java discovery/probing, file hashing, Maven path utils).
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
