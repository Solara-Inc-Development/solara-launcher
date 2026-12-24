import type { NewsArticle } from '@modrinth/ui'
import { queryOptions } from '@tanstack/vue-query'

import { product } from '@/config'
import { fetchSolaraBootstrapReleases } from '@/platform/solara-catalog'
import releaseThumbnail from '@modrinth/assets/solara/logo.svg?url'

export type ReleaseNews = {
	publicVersion: string
	internalVersion?: string
	publishedAt?: string
	verifiedAt: string
	channel?: string
	notes?: string
}

export type SolaraNewsItem = NewsArticle & {
	id: string
	publicVersion: string
	channel: string
	notes: string
	bullets: string[]
}

export const newsKeys = {
	bootstrap: ['news', 'bootstrap-releases'] as const,
}

function cleanMarkdownLine(line: string): string {
	return line
		.replace(/^#{1,6}\s+/, '')
		.replace(/^[-*]\s+/, '')
		.replace(/\*\*(.*?)\*\*/g, '$1')
		.replace(/`([^`]+)`/g, '$1')
		.trim()
}

function splitSentences(text: string): string[] {
	return text
		.split(/(?<=[.!?])\s+/)
		.map((part) => cleanMarkdownLine(part))
		.filter((part) => part.length > 0)
}

function extractHeadlineAndSummary(release: ReleaseNews): {
	headline: string
	summary: string
	bullets: string[]
} {
	const rawNotes = (release.notes ?? '').trim()
	if (!rawNotes) {
		return {
			headline: `${product.name} ${release.publicVersion}`,
			summary:
				release.channel === 'stable'
					? 'Read the release notes and update highlights.'
					: 'Read the Windows testing preview notes and changes.',
			bullets: [],
		}
	}

	const lines = rawNotes
		.split('\n')
		.map((l) => l.trim())
		.filter((l) => l.length > 0 && !l.startsWith('Updater-signed Windows testing preview'))

	let headline = `${product.name} ${release.publicVersion}`
	const bullets: string[] = []
	const proseLines: string[] = []
	for (const line of lines) {
		if (line.startsWith('# Changelog')) continue
		if (line.startsWith('- ') || line.startsWith('* ')) {
			const cleaned = cleanMarkdownLine(line)
			if (cleaned) bullets.push(cleaned)
			continue
		}
		if (line.startsWith('## ')) {
			const cleaned = cleanMarkdownLine(line)
			if (headline === `${product.name} ${release.publicVersion}` && cleaned.length >= 6) {
				headline = cleaned
			}
			continue
		}
		const cleaned = cleanMarkdownLine(line)
		if (headline === `${product.name} ${release.publicVersion}` && cleaned.length >= 8 && cleaned.length <= 90) {
			headline = cleaned
		} else if (cleaned.length > 0) {
			proseLines.push(cleaned)
		}
	}

	if (bullets.length === 0 && proseLines.length > 0) {
		const sentences = splitSentences(proseLines.join(' '))
		if (headline === `${product.name} ${release.publicVersion}` && sentences[0]) {
			const first = sentences[0].replace(/[.!?]+$/, '')
			if (first.length <= 78) headline = first
		}
		bullets.push(...sentences)
	}

	const summary =
		bullets[0] ||
		proseLines[0] ||
		(release.channel === 'stable'
			? 'Read the release notes.'
			: 'Read the Windows testing preview notes.')

	return { headline, summary, bullets }
}

export function bootstrapReleasesQueryOptions() {
	return queryOptions({
		queryKey: newsKeys.bootstrap,
		queryFn: async ({ signal }): Promise<ReleaseNews[]> => fetchSolaraBootstrapReleases(signal),
		staleTime: 5 * 60 * 1000,
		retry: false,
		refetchOnMount: false,
		refetchOnWindowFocus: false,
		refetchOnReconnect: false,
	})
}

export function releasesToNews(releases: ReleaseNews[]): SolaraNewsItem[] {
	return releases.slice(0, 30).map((release) => {
		const { headline, summary, bullets } = extractHeadlineAndSummary(release)
		return {
			id: release.publicVersion,
			publicVersion: release.publicVersion,
			channel: release.channel === 'stable' ? 'Stable' : 'Testing Preview',
			path: `${product.source}/releases/tag/${release.publicVersion}`,
			thumbnail: releaseThumbnail,
			title:
				headline !== `${product.name} ${release.publicVersion}`
					? headline
					: `${product.name} ${release.publicVersion}`,
			summary,
			date: release.publishedAt || release.verifiedAt,
			notes: (release.notes ?? '').trim() || summary,
			bullets,
		}
	})
}
