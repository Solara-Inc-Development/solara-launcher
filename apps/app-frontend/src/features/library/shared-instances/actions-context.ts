import { createContext } from '@modrinth/ui'
import { computed, type ComputedRef } from 'vue'

import { isRemoteFeatureEnabled } from '@/platform/solara-local-only'

import type { UninstalledSharedInstance } from './types'

export type SharedInstanceInstallOptions = {
	event?: MouseEvent
	onInstalled?: () => void
}

export interface SharedInstanceActionsContext {
	loadingIds: ComputedRef<Set<string>>
	removing: ComputedRef<boolean>
	install: (instance: UninstalledSharedInstance, options?: SharedInstanceInstallOptions) => void
	prefetchInstall: (instance: UninstalledSharedInstance) => void
	requestRemove: (instances: UninstalledSharedInstance[], event?: MouseEvent) => void
}

const EMPTY_LOADING_IDS = new Set<string>()

export const [injectSharedInstanceActions, provideSharedInstanceActions] =
	createContext<SharedInstanceActionsContext>('SharedInstanceModals', 'sharedInstanceActions')

/**
 * Local-only provider (Phase 2): replaces the heavy mounted
 * `<SharedInstanceModals>` tree and dead remote lock polling with a
 * zero-overhead no-op context while upstream shared instances remain disabled.
 */
export function setupSharedInstanceActionsProvider() {
	provideSharedInstanceActions({
		loadingIds: computed(() => EMPTY_LOADING_IDS),
		removing: computed(() => false),
		install: () => {
			if (!isRemoteFeatureEnabled('sharedInstances')) return
		},
		prefetchInstall: () => {
			if (!isRemoteFeatureEnabled('sharedInstances')) return
		},
		requestRemove: () => {
			if (!isRemoteFeatureEnabled('sharedInstances')) return
		},
	})
}
