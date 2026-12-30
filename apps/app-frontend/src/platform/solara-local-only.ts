/**
 * Solara-owned local-only feature boundary (Phase 2 decoupling).
 *
 * Remote upstream services (Modrinth shared-instances, archon, and kyros
 * cloud hosting) are intentionally disabled in Solara Launcher. This module
 * centralizes honest status checks and avoids background polling or dead
 * modal trees from mounting at startup.
 */
export const DISABLED_REMOTE_FEATURES = {
	sharedInstances: false,
	archonHosting: false,
	kyrosNodeFiles: false,
} as const

export type DisabledRemoteFeature = keyof typeof DISABLED_REMOTE_FEATURES

export const LOCAL_ONLY_FEATURE_MESSAGE =
	'This feature requires an upstream remote service that is disabled in Solara Launcher.'

export function isRemoteFeatureEnabled(feature: DisabledRemoteFeature): boolean {
	return DISABLED_REMOTE_FEATURES[feature]
}
