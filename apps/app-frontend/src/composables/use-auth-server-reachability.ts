import { useDebugLogger } from '@modrinth/ui'
import { useQuery } from '@tanstack/vue-query'
import { computed, onMounted, onUnmounted, watch } from 'vue'

import { check_reachable } from '@/helpers/auth.js'

export const AUTH_REACHABILITY_QUERY_KEY = ['authServerReachability'] as const
export const AUTH_REACHABLE_POLL_INTERVAL_MS = 5 * 60 * 1000
export const AUTH_UNREACHABLE_POLL_INTERVAL_MS = 10 * 1000

/**
 * Poll every 10s while Mojang auth servers are unreachable so the warning banner
 * clears automatically as soon as connectivity returns; relax to 5m once healthy.
 */
export function getAuthReachabilityRefetchInterval(status?: string): number {
	return status === 'error'
		? AUTH_UNREACHABLE_POLL_INTERVAL_MS
		: AUTH_REACHABLE_POLL_INTERVAL_MS
}

export function useAuthServerReachability(options?: { listenToWindowEvents?: boolean }) {
	const debug = useDebugLogger('AuthReachableChecker')
	const shouldListen = options?.listenToWindowEvents ?? true

	const query = useQuery({
		queryKey: AUTH_REACHABILITY_QUERY_KEY,
		queryFn: async () => {
			await check_reachable()
			debug('Auth servers are reachable')
			return true
		},
		refetchInterval: (q) => getAuthReachabilityRefetchInterval(q.state.status),
		refetchIntervalInBackground: false,
		refetchOnWindowFocus: 'always',
		refetchOnReconnect: 'always',
		retry: false,
	})

	const isUnreachable = computed(() => query.isError.value && !query.isLoading.value)
	const isChecking = computed(() => query.isFetching.value)

	function recheck() {
		if (!query.isFetching.value) {
			void query.refetch()
		}
	}

	watch(isUnreachable, (unreachable, wasUnreachable) => {
		if (unreachable) {
			console.warn('Failed to reach auth servers', query.error.value)
		} else if (wasUnreachable) {
			debug('Auth servers are reachable again; clearing warning banner')
		}
	})

	function handleOnline() {
		recheck()
	}

	function handleVisibilityChange() {
		if (document.visibilityState === 'visible' && query.isError.value) {
			recheck()
		}
	}

	if (shouldListen) {
		onMounted(() => {
			window.addEventListener('online', handleOnline)
			document.addEventListener('visibilitychange', handleVisibilityChange)
		})

		onUnmounted(() => {
			window.removeEventListener('online', handleOnline)
			document.removeEventListener('visibilitychange', handleVisibilityChange)
		})
	}

	return {
		query,
		isUnreachable,
		isChecking,
		recheck,
	}
}
