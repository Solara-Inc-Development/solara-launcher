import type { AbstractModrinthClient } from '../core/abstract-client'
import type { AbstractModule } from '../core/abstract-module'
import { ArchonContentV1Module } from './archon/content/v1'
import { ArchonIconsV1Module } from './archon/icons/v1'
import { ArchonServersV0Module } from './archon/servers/v0'
import { ISO3166Module } from './iso3166'
import { KyrosBackupsV1Module } from './kyros/backups/v1'
import { KyrosContentV1Module } from './kyros/content/v1'
import { KyrosFilesV0Module } from './kyros/files/v0'
import { KyrosFilesV1Module } from './kyros/files/v1'
import { KyrosFlameAnvilV1Module } from './kyros/flameanvil/v1'
import { LabrinthVersionsV2Module, LabrinthVersionsV3Module } from './labrinth'
import { LabrinthAttributionInternalModule } from './labrinth/attribution/internal'
import { LabrinthCollectionsModule } from './labrinth/collections'
import { LabrinthExternalProjectsInternalModule } from './labrinth/external-projects/internal'
import { LabrinthGeoIpModule } from './labrinth/geoip'
import { LabrinthGlobalsInternalModule } from './labrinth/globals/internal'
import { LabrinthImagesV3Module } from './labrinth/images/v3'
import { LabrinthModerationInternalModule } from './labrinth/moderation/internal'
import { LabrinthNotificationsV2Module } from './labrinth/notifications/v2'
import { LabrinthProjectsV2Module } from './labrinth/projects/v2'
import { LabrinthProjectsV3Module } from './labrinth/projects/v3'
import { LabrinthStateModule } from './labrinth/state'
import { LabrinthTagsV2Module } from './labrinth/tags/v2'
import { LabrinthUsersV2Module } from './labrinth/users/v2'
import { LabrinthUsersV3Module } from './labrinth/users/v3'
import { LauncherMetaManifestV0Module } from './launcher-meta/v0'
import { MclogsInsightsV1Module } from './mclogs/insights/v1'
import { MclogsLogsV1Module } from './mclogs/logs/v1'
import { PaperVersionsV3Module } from './paper/v3'
import { PurpurVersionsV2Module } from './purpur/v2'
import { SharedInstancesInstancesV1Module } from './shared-instances/instances/v1'

type ModuleConstructor = new (client: AbstractModrinthClient) => AbstractModule

/**
 * Active API client module registry (trimmed of unused upstream-only billing,
 * payout, analytics, OAuth, team, moderation, and hosting-internal modules).
 */
export const MODULE_REGISTRY = {
	archon_content_v1: ArchonContentV1Module,
	archon_icons_v1: ArchonIconsV1Module,
	archon_servers_v0: ArchonServersV0Module,
	iso3166_data: ISO3166Module,
	mclogs_insights_v1: MclogsInsightsV1Module,
	mclogs_logs_v1: MclogsLogsV1Module,
	launchermeta_manifest_v0: LauncherMetaManifestV0Module,
	kyros_backups_v1: KyrosBackupsV1Module,
	kyros_content_v1: KyrosContentV1Module,
	kyros_files_v0: KyrosFilesV0Module,
	kyros_files_v1: KyrosFilesV1Module,
	kyros_flameanvil_v1: KyrosFlameAnvilV1Module,
	labrinth_attribution_internal: LabrinthAttributionInternalModule,
	labrinth_collections: LabrinthCollectionsModule,
	labrinth_external_projects_internal: LabrinthExternalProjectsInternalModule,
	labrinth_geoip: LabrinthGeoIpModule,
	labrinth_globals_internal: LabrinthGlobalsInternalModule,
	labrinth_images_v3: LabrinthImagesV3Module,
	labrinth_moderation_internal: LabrinthModerationInternalModule,
	labrinth_notifications_v2: LabrinthNotificationsV2Module,
	labrinth_projects_v2: LabrinthProjectsV2Module,
	labrinth_projects_v3: LabrinthProjectsV3Module,
	labrinth_state: LabrinthStateModule,
	labrinth_tags_v2: LabrinthTagsV2Module,
	labrinth_users_v2: LabrinthUsersV2Module,
	labrinth_users_v3: LabrinthUsersV3Module,
	labrinth_versions_v2: LabrinthVersionsV2Module,
	labrinth_versions_v3: LabrinthVersionsV3Module,
	paper_versions_v3: PaperVersionsV3Module,
	purpur_versions_v2: PurpurVersionsV2Module,
	sharedinstances_instances_v1: SharedInstancesInstancesV1Module,
} as const satisfies Record<string, ModuleConstructor>

export type ModuleID = keyof typeof MODULE_REGISTRY

/**
 * Parse a module ID into [api, moduleName] tuple
 *
 * @param id - Module ID in format `<api>_<module>` (e.g., 'labrinth_projects_v2')
 * @returns Tuple of [api, moduleName] (e.g., ['labrinth', 'projects_v2'])
 * @throws Error if module ID doesn't match expected format
 */
export function parseModuleID(id: string): [string, string] {
	const parts = id.split('_')
	if (parts.length < 2) {
		throw new Error(
			`Invalid module ID "${id}". Expected format: <api>_<module> (e.g., "labrinth_projects_v2")`,
		)
	}
	const api = parts[0]
	const moduleName = parts.slice(1).join('_')
	return [api, moduleName]
}

/**
 * Build nested module structure from flat registry
 */
export function buildModuleStructure(): Record<string, Record<string, ModuleConstructor>> {
	const structure: Record<string, Record<string, ModuleConstructor>> = {}

	for (const [id, constructor] of Object.entries(MODULE_REGISTRY)) {
		const [api, moduleName] = parseModuleID(id)

		if (!structure[api]) {
			structure[api] = {}
		}

		structure[api][moduleName] = constructor
	}

	return structure
}

type ParseAPI<T extends string> = T extends `${infer API}_${string}` ? API : never
type ParseModule<T extends string, API extends string> = T extends `${API}_${infer Module}`
	? Module
	: never

type GroupByAPI<Registry extends Record<string, ModuleConstructor>> = {
	[API in ParseAPI<keyof Registry & string>]: {
		[Module in ParseModule<keyof Registry & string, API>]: InstanceType<
			Registry[`${API}_${Module}`]
		>
	}
}

export type InferredClientModules = GroupByAPI<typeof MODULE_REGISTRY>
