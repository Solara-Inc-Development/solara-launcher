/**
 * Solara-owned catalog & platform facade (Phase 2 migration boundary).
 *
 * Isolates public content discovery (Modrinth v2/v3 public catalog, Solara
 * CurseForge proxy, and Solara release/update metadata) behind Solara types so
 * remaining upstream packages can be replaced incrementally in Phase 3 without
 * rewriting UI screens.
 */
import { API_ORIGIN, buildNumber, isDownloadable } from '../../../../packages/shared/domain.mjs'
import { config, product } from '@/config'
import type { ReleaseNews } from '@/features/news/queries'

export interface SolaraCatalogSummary {
	labrinthBaseUrl: string
	solaraApiOrigin: string
	sourceRepo: string
}

export const solaraCatalogEndpoints: SolaraCatalogSummary = {
	labrinthBaseUrl: config.labrinthBaseUrl,
	solaraApiOrigin: API_ORIGIN,
	sourceRepo: product.source,
}

export async function fetchSolaraBootstrapReleases(signal?: AbortSignal): Promise<ReleaseNews[]> {
	const controller = new AbortController()
	const timeoutId = setTimeout(() => controller.abort(), 10_000)
	const onExternalAbort = () => controller.abort()
	if (signal) {
		if (signal.aborted) {
			clearTimeout(timeoutId)
			controller.abort()
		} else {
			signal.addEventListener('abort', onExternalAbort, { once: true })
		}
	}

	try {
		const response = await fetch(`${API_ORIGIN}/v1/launcher/bootstrap`, {
			signal: controller.signal,
			credentials: 'omit',
		})
		if (!response.ok) {
			throw new Error(`Failed to fetch Solara bootstrap feed: HTTP ${response.status}`)
		}
		const feed: { releases?: ReleaseNews[] } | null = await response.json()
		return (Array.isArray(feed?.releases) ? feed.releases : [])
			.filter(isDownloadable)
			.sort((a, b) => buildNumber(b.publicVersion) - buildNumber(a.publicVersion))
			.slice(0, 30)
	} finally {
		clearTimeout(timeoutId)
		signal?.removeEventListener('abort', onExternalAbort)
	}
}
