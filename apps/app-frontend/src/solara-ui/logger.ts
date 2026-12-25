/**
 * Lightweight scoped debug logger for Solara Launcher frontend modules.
 * Quiet in production builds unless `localStorage['solara.debug'] === 'true'`.
 */
export function useDebugLogger(scope: string): (...args: unknown[]) => void {
	return (...args: unknown[]) => {
		const enabled =
			import.meta.env.DEV ||
			(typeof window !== 'undefined' && window.localStorage?.getItem('solara.debug') === 'true')
		if (!enabled) return
		console.debug(`[solara:${scope}]`, ...args)
	}
}
