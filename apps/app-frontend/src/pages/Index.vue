<script setup lang="ts">
import {
	CheckIcon,
	ChevronDownIcon,
	ChevronLeftIcon,
	FolderOpenIcon,
	ChevronRightIcon,
	ClockIcon,
	StarIcon,
	DropdownIcon,
	ExternalIcon,
	EyeIcon,
	EyeOffIcon,
	HomeIcon,
	LogInIcon,
	LogOutIcon,
	PackageIcon,
	PaletteIcon,
	PlayIcon,
	PlusIcon,
	SettingsIcon,
	SpinnerIcon,
	StopCircleIcon,
	TrashIcon,
	UserPlusIcon,
	XIcon,
} from '@modrinth/assets'
import {
	Avatar,
	injectNotificationManager,
	NewModal,
	SkinPreviewRenderer,
} from '@modrinth/ui'
import { Button } from '@/solara-ui'
import { useQuery } from '@tanstack/vue-query'
import { useDocumentVisibility, usePreferredReducedMotion, useWindowFocus } from '@vueuse/core'
import dayjs from 'dayjs'
import {
	computed,
	inject,
	nextTick,
	onBeforeUnmount,
	onMounted,
	ref,
	useTemplateRef,
	watchEffect,
} from 'vue'
import { useRouter } from 'vue-router'

import ScenePicker from '@/features/home/ScenePicker.vue'
import CoverPrint from '@/features/home/CoverPrint.vue'
import { reducedMotion } from '@/features/home/motion'
import { readPreference, savePreference } from '@/features/home/preferences'
import { biomeCover, readFeatured, saveFeatured, syncInstanceCovers } from '@/features/home/scenes'
import FavoriteButton from '@/features/library/FavoriteButton.vue'
import { isFavorite, playSeconds } from '@/features/library/use-favorites'
import { showInstanceInFolder } from '@/helpers/utils.js'
import defaultSteveSkin from '@/assets/skins/steve.png'
import { useRunningGames } from '@/app/runtime/running-games'
import { handleSevereError } from '@/composables/use-error.js'
import { buildNumber } from '../../../../packages/shared/domain.mjs'
import { product } from '@/config'
import { useHiddenInstances } from '@/features/library/hidden-instances/use-hidden-instances'
import { useMinecraftAccounts } from '@/features/minecraft-accounts/use-minecraft-accounts'
import {
	bootstrapReleasesQueryOptions,
	releasesToNews,
	type ReleaseNews,
	type SolaraNewsItem,
} from '@/features/news/queries'
import { injectSettingsActions } from '@/features/settings/settings-actions'
import { getInstanceIconUrl, kill as killInstance, run as runInstance } from '@/helpers/instance'
import type { GameInstance } from '@/helpers/types'
import { VERIFIED_VERSION_HISTORY, type VersionChangelog } from '@/helpers/version-history'
import { instanceListQueryOptions } from '@/pages/instance/query-options'
import { useRootBreadcrumb } from '@/shared/breadcrumbs'

defineOptions({
	name: 'HomePage',
})

useRootBreadcrumb({
	slot: 'root',
	id: 'home',
	label: 'Home',
	to: '/',
	visual: { type: 'icon', component: HomeIcon },
})

const mc = useMinecraftAccounts()
const {
	accounts,
	loginDisabled,
	loginStageMessage,
	loginSlowWarning,
	selectedAccount,
	username,
	equippedSkin,
	equippedSkinTexture,
	equippedCapeTexture,
	avatarUrl,
	getAccountAvatarUrl,
	setAccount,
	login,
	cancelLogin,
	logout,
} = mc

// Account dropdown state (when logged in)
const accountMenuOpen = ref(false)
const accountMenuRef = ref<HTMLElement | null>(null)

function handleDocumentClick(event: MouseEvent) {
	if (!selector.value?.contains(event.target as Node)) expanded.value = false
	if (
		accountMenuOpen.value &&
		accountMenuRef.value &&
		!accountMenuRef.value.contains(event.target as Node)
	) {
		accountMenuOpen.value = false
	}
}

function handleEscapeKey(event: KeyboardEvent) {
	if (event.key === 'Escape') {
		if (expanded.value) {
			expanded.value = false
			heroButton.value?.focus()
		}
	}
	if (event.key === 'Escape' && accountMenuOpen.value) {
		accountMenuOpen.value = false
	}
}

const previewUserHidden = ref(readPreference('solara.home.skin.visible') !== 'true')
const previewOpen = computed(() => !previewUserHidden.value)
const webglSupported = ref(true)
const heroInView = ref(true)
const windowFocused = useWindowFocus()
const documentVisibility = useDocumentVisibility()
const systemReducedMotion = usePreferredReducedMotion()
const previewStage = ref<HTMLElement>()
let observer: IntersectionObserver | undefined

function checkWebGLSupport(): boolean {
	try {
		const canvas = document.createElement('canvas')
		const gl = canvas.getContext('webgl2') || canvas.getContext('webgl')
		if (gl && 'getExtension' in gl) {
			gl.getExtension('WEBGL_lose_context')?.loseContext()
		}
		return Boolean(gl)
	} catch {
		return false
	}
}

const isMotionReduced = computed(
	() => reducedMotion.value || systemReducedMotion.value === 'reduce',
)

const shouldRenderHeroSkin = computed(
	() =>
		previewOpen.value &&
		webglSupported.value &&
		!isMotionReduced.value &&
		heroInView.value &&
		windowFocused.value &&
		documentVisibility.value === 'visible',
)

function togglePreview() {
	expanded.value = false
	const nextHidden = !previewUserHidden.value
	previewUserHidden.value = nextHidden
	savePreference('solara.home.skin.visible', String(!nextHidden))
}

function scrollToBelowFold() {
	const el = document.getElementById('solara-below-fold')
	if (el) {
		el.scrollIntoView({ behavior: 'smooth', block: 'start' })
	}
}

const router = useRouter()
const { handleError } = injectNotificationManager()
const showCreationModal = inject<(() => void) | undefined>('showCreationModal', undefined)
const settingsActions = injectSettingsActions(null)

// --- Jump Back In (Real Instances + Running Processes) ---
const instancesQuery = useQuery(instanceListQueryOptions())
const { hiddenIds } = useHiddenInstances()
const { ids: runningInstanceIds, refresh: refreshRunningProcesses } = useRunningGames()
const launchingInstanceIds = ref<Set<string>>(new Set())

const visibleInstances = computed<GameInstance[]>(() =>
	((instancesQuery.data.value ?? []) as GameInstance[]).filter(
		(inst) => !hiddenIds.value.has(inst.id),
	),
)

watchEffect(() => {
	syncInstanceCovers(visibleInstances.value.map((inst) => inst.id))
})

const sortedInstances = computed<GameInstance[]>(() =>
	[...visibleInstances.value].sort((a, b) => {
		const aRunning = runningInstanceIds.value.has(a.id) ? 1 : 0
		const bRunning = runningInstanceIds.value.has(b.id) ? 1 : 0
		if (aRunning !== bRunning) return bRunning - aRunning
		const aTime = Math.max(
			a.last_played ? dayjs(a.last_played).valueOf() : 0,
			dayjs(a.created).valueOf(),
		)
		const bTime = Math.max(
			b.last_played ? dayjs(b.last_played).valueOf() : 0,
			dayjs(b.created).valueOf(),
		)
		if (aTime === bTime) return a.name.localeCompare(b.name)
		return bTime - aTime
	}),
)

const filter = ref<'recent' | 'favorites'>('recent')
const selectedId = ref(readFeatured())
const selected = computed(
	() =>
		visibleInstances.value.find((item) => item.id === selectedId.value) ?? sortedInstances.value[0],
)
const recentInstances = computed(() =>
	(filter.value === 'favorites'
		? sortedInstances.value.filter(isFavorite)
		: sortedInstances.value
	).slice(0, 4),
)
const expanded = ref(false)
const selector = ref<HTMLElement>()
const heroButton = ref<HTMLButtonElement>()
function selectInstance(id: string) {
	selectedId.value = id
	saveFeatured(id)
	expanded.value = false
	void nextTick(() => heroButton.value?.focus({ preventScroll: true }))
}
function canLaunch(inst: GameInstance) {
	return (
		!isInstanceLaunching(inst.id) &&
		(isInstanceRunning(inst.id) || (!inst.launch_blocked && inst.install_stage === 'installed'))
	)
}
function playLabel(inst: GameInstance) {
	if (isInstanceLaunching(inst.id)) return isInstanceRunning(inst.id) ? 'Stopping…' : 'Starting…'
	if (isInstanceRunning(inst.id)) return 'Stop'
	if (inst.install_stage?.includes('installing')) return 'Installing…'
	if (!canLaunch(inst)) return 'Unavailable'
	return 'Play'
}

function isInstanceRunning(id: string): boolean {
	return runningInstanceIds.value.has(id)
}

function isInstanceLaunching(id: string): boolean {
	return launchingInstanceIds.value.has(id)
}

function formatLoaderName(loader: string): string {
	const normalized = (loader || 'vanilla').toLowerCase()
	if (normalized === 'neoforge') return 'NeoForge'
	return normalized.charAt(0).toUpperCase() + normalized.slice(1)
}

function formatLastPlayed(inst: GameInstance): string {
	if (isInstanceRunning(inst.id)) return 'Playing now'
	if (!inst.last_played) return 'Never played'
	const played = dayjs(inst.last_played)
	if (!played.isValid()) return 'Ready to play'
	const diffHours = dayjs().diff(played, 'hour')
	if (diffHours < 1) return 'Played just now'
	if (diffHours < 24) return `Played ${diffHours}h ago`
	const diffDays = dayjs().diff(played, 'day')
	if (diffDays === 1) return 'Played yesterday'
	if (diffDays < 30) return `Played ${diffDays}d ago`
	return `Played ${played.format('MMM D')}`
}

function formatPlaytime(inst: GameInstance): string | null {
	const totalSeconds = playSeconds(inst)
	if (totalSeconds < 60) return null
	const hours = Math.floor(totalSeconds / 3600)
	const minutes = Math.floor((totalSeconds % 3600) / 60)
	if (hours > 0) return `${hours}h ${minutes}m`
	return `${minutes}m`
}

function openInstancePage(id: string) {
	void router.push(`/instance/${encodeURIComponent(id)}`)
}

async function handleToggleInstance(inst: GameInstance) {
	if (isInstanceLaunching(inst.id)) return
	const nextLaunching = new Set(launchingInstanceIds.value)
	nextLaunching.add(inst.id)
	launchingInstanceIds.value = nextLaunching
	try {
		if (isInstanceRunning(inst.id)) {
			await killInstance(inst.id).catch(handleError)
		} else if (!inst.launch_blocked && inst.install_stage === 'installed') {
			await runInstance(inst.id).catch((err) => handleSevereError(err, { instanceId: inst.id }))
		} else {
			openInstancePage(inst.id)
		}
		await refreshRunningProcesses()
	} finally {
		const done = new Set(launchingInstanceIds.value)
		done.delete(inst.id)
		launchingInstanceIds.value = done
	}
}

const quickLaunchpadItems = [
	{
		id: 'modpacks',
		title: 'Modpacks',
		description: 'Modrinth & CurseForge',
		icon: PackageIcon,
		accentClass: 'solara-pad-cyan',
		action: () => void router.push('/browse/modpack'),
	},
	{
		id: 'create',
		title: 'Create Instance',
		description: 'Choose a version',
		icon: PlusIcon,
		accentClass: 'solara-pad-emerald',
		action: () => showCreationModal?.(),
	},
	{
		id: 'skins',
		title: 'Skin Studio',
		description: 'Skins & capes',
		icon: PaletteIcon,
		accentClass: 'solara-pad-amber',
		action: () => void router.push('/skins'),
	},
	{
		id: 'settings',
		title: 'Settings',
		description: 'Java, memory & theme',
		icon: SettingsIcon,
		accentClass: 'solara-pad-blue',
		action: () => settingsActions?.openSettings(),
	},
] as const

const shortcuts = computed(() =>
	visibleInstances.value.length ? quickLaunchpadItems : quickLaunchpadItems.slice(2),
)

onMounted(() => {
	webglSupported.value = checkWebGLSupport()
	observer = new IntersectionObserver(([entry]) => {
		heroInView.value = entry.isIntersecting
	})
	if (previewStage.value) observer.observe(previewStage.value)
	document.addEventListener('click', handleDocumentClick)
	document.addEventListener('keydown', handleEscapeKey)
})

onBeforeUnmount(() => {
	observer?.disconnect()
	document.removeEventListener('click', handleDocumentClick)
	document.removeEventListener('keydown', handleEscapeKey)
})

// 3D animated skin props matching Skin Editor
const heroSkinTexture = computed(() => equippedSkinTexture.value || defaultSteveSkin)
const heroSkinVariant = computed<'CLASSIC' | 'SLIM' | 'UNKNOWN'>(
	() => equippedSkin.value?.variant ?? 'CLASSIC',
)
const heroCapeTexture = computed(() => equippedCapeTexture.value)
const heroAnimationConfig = {
	baseAnimation: 'idle',
	randomAnimations: [
		'solara_wave',
		'solara_sit_stand',
		'solara_cheer_jump',
		'solara_stretch',
		'solara_look_around',
		'solara_salute',
	],
	randomAnimationInterval: 5000,
	transitionDuration: 0.25,
}

async function handleSelectAccount(account: (typeof accounts.value)[number]) {
	accountMenuOpen.value = false
	await setAccount(account)
}

async function handleAddAccount() {
	accountMenuOpen.value = false
	await login()
}

async function handleLogoutCurrent() {
	if (!selectedAccount.value) return
	const id = selectedAccount.value.profile.id
	accountMenuOpen.value = false
	await logout(id)
}

async function handleRemoveAccount(id: string) {
	await logout(id)
	if (accounts.value.length === 0) {
		accountMenuOpen.value = false
	}
}

// --- News (last 30 max) ---
const bootstrapQuery = useQuery(bootstrapReleasesQueryOptions())

const fallbackNewsItems = computed<SolaraNewsItem[]>(() =>
	VERIFIED_VERSION_HISTORY.slice(0, 30).map((entry) => ({
		id: entry.version,
		publicVersion: entry.version,
		channel: entry.channel,
		path: `${product.source}/releases/tag/${entry.version}`,
		thumbnail: '',
		title: entry.title,
		summary: entry.featuresAdded[0] ?? entry.issuesFixed[0] ?? '',
		date: entry.date,
		notes: [
			...entry.featuresAdded.map((item) => `- ${item}`),
			...entry.issuesFixed.map((item) => `- ${item}`),
		].join('\n'),
		bullets: [...entry.featuresAdded, ...entry.issuesFixed],
	})),
)

const allNewsItems = computed<SolaraNewsItem[]>(() => {
	const live = releasesToNews(bootstrapQuery.data.value ?? [])
	const source = live.length > 0 ? live : fallbackNewsItems.value
	return source.slice(0, 30)
})

const featuredNewsItems = computed(() => allNewsItems.value.slice(0, 5))
const leadNewsItem = computed(() => featuredNewsItems.value[0] ?? null)
const secondaryNewsItems = computed(() => featuredNewsItems.value.slice(1, 5))

const UPDATES_PER_PAGE = 4
const updatesPage = ref(0)
const totalUpdatesPages = computed(() =>
	Math.max(1, Math.ceil(Math.min(allVersionUpdates.value.length, 16) / UPDATES_PER_PAGE)),
)
const visibleUpdateCards = computed(() => {
	const pool = allVersionUpdates.value.slice(0, 16)
	const safePage = Math.min(updatesPage.value, Math.max(0, totalUpdatesPages.value - 1))
	const start = safePage * UPDATES_PER_PAGE
	return pool.slice(start, start + UPDATES_PER_PAGE)
})
function changeUpdatesPage(direction: -1 | 1) {
	const next = updatesPage.value + direction
	if (next >= 0 && next < totalUpdatesPages.value) {
		updatesPage.value = next
	}
}

// --- Version History / Updates (last 30 max) ---
function parseBootstrapReleaseToChangelog(
	release: ReleaseNews,
	isLatest: boolean,
): VersionChangelog {
	const raw = (release.notes ?? '').trim()
	const lines = raw
		.split('\n')
		.map((line) => line.trim())
		.filter((line) => line.length > 0 && !line.startsWith('Updater-signed Windows testing preview'))

	let title = `Solara Launcher ${release.publicVersion}`
	const featuresAdded: string[] = []
	const issuesFixed: string[] = []
	const futureUpdates: string[] = []
	const proseLines: string[] = []

	for (const line of lines) {
		if (line.startsWith('# Changelog')) continue
		if (line.startsWith('- ') || line.startsWith('* ')) {
			const clean = line
				.replace(/^[-*]\s+/, '')
				.replace(/\*\*(.*?)\*\*/g, '$1')
				.replace(/`([^`]+)`/g, '$1')
				.trim()
			if (!clean) continue
			if (/\b(fix|fixed|resolv|bug|crash|guard|prevent|black screen|strip|clean)\b/i.test(clean)) {
				issuesFixed.push(clean)
			} else if (/\b(future|upcoming|planned|pending|next)\b/i.test(clean)) {
				futureUpdates.push(clean)
			} else {
				featuresAdded.push(clean)
			}
			continue
		}
		if (line.startsWith('## ')) {
			const cleanHeading = line.replace(/^#{1,6}\s+/, '').trim()
			if (title === `Solara Launcher ${release.publicVersion}` && cleanHeading.length >= 6) {
				title = cleanHeading
			}
			continue
		}
		const cleanText = line
			.replace(/^#{1,6}\s+/, '')
			.replace(/\*\*(.*?)\*\*/g, '$1')
			.replace(/`([^`]+)`/g, '$1')
			.trim()
		if (title === `Solara Launcher ${release.publicVersion}` && cleanText.length >= 6 && cleanText.length <= 90) {
			title = cleanText
		} else if (cleanText.length > 0) {
			proseLines.push(cleanText)
		}
	}

	if (featuresAdded.length === 0 && issuesFixed.length === 0 && proseLines.length > 0) {
		const sentences = proseLines
			.join(' ')
			.split(/(?<=[.!?])\s+/)
			.map((s) => s.trim())
			.filter(Boolean)
		if (title === `Solara Launcher ${release.publicVersion}` && sentences[0]) {
			const first = sentences[0].replace(/[.!?]+$/, '')
			if (first.length <= 76) title = first
		}
		for (const sentence of sentences) {
			if (/\b(fix|fixed|resolv|bug|crash|guard|prevent)\b/i.test(sentence)) {
				issuesFixed.push(sentence)
			} else {
				featuresAdded.push(sentence)
			}
		}
	}

	if (featuresAdded.length === 0 && issuesFixed.length === 0) {
		featuresAdded.push(
			release.channel === 'stable'
				? `Published verified Solara Launcher ${release.publicVersion} release.`
				: `Published signed Windows testing preview ${release.publicVersion}.`,
		)
	}
	if (issuesFixed.length === 0) {
		issuesFixed.push('General stability, packaging, and launcher reliability improvements.')
	}
	if (futureUpdates.length === 0) {
		futureUpdates.push('Continued independent launcher core development and UI polish.')
	}

	return {
		version: release.publicVersion,
		title,
		date: formatDate(release.publishedAt || release.verifiedAt),
		channel: release.channel === 'stable' ? 'Stable' : 'Testing Preview',
		isLatest,
		featuresAdded: featuresAdded.slice(0, 6),
		issuesFixed: issuesFixed.slice(0, 6),
		futureUpdates: futureUpdates.slice(0, 4),
	}
}

const allVersionUpdates = computed<VersionChangelog[]>(() => {
	const curatedByVersion = new Map<string, VersionChangelog>()
	for (const item of VERIFIED_VERSION_HISTORY) {
		curatedByVersion.set(item.version, item)
	}

	const liveReleases = bootstrapQuery.data.value ?? []
	const merged: VersionChangelog[] = []
	const seen = new Set<string>()

	// Always keep top curated entries first if live hasn't synced the newest tag yet
	for (const curated of VERIFIED_VERSION_HISTORY) {
		if (!seen.has(curated.version)) {
			seen.add(curated.version)
			merged.push(curated)
		}
	}

	for (const release of liveReleases) {
		if (seen.has(release.publicVersion)) continue
		seen.add(release.publicVersion)
		const curated = curatedByVersion.get(release.publicVersion)
		merged.push(curated ?? parseBootstrapReleaseToChangelog(release, merged.length === 0))
	}

	return merged
		.sort((a, b) => buildNumber(b.version) - buildNumber(a.version))
		.slice(0, 30)
		.map((entry, idx) => ({
			...entry,
			isLatest: idx === 0,
		}))
})

// Modals
const newsDetailModal = useTemplateRef<InstanceType<typeof NewModal>>('newsDetailModal')
const allNewsModal = useTemplateRef<InstanceType<typeof NewModal>>('allNewsModal')
const updateDetailModal = useTemplateRef<InstanceType<typeof NewModal>>('updateDetailModal')
const allVersionsModal = useTemplateRef<InstanceType<typeof NewModal>>('allVersionsModal')

const activeNewsItem = ref<SolaraNewsItem | null>(null)
const activeVersionEntry = ref<VersionChangelog | null>(null)

function openNewsDetail(item: SolaraNewsItem) {
	activeNewsItem.value = item
	allNewsModal.value?.hide()
	newsDetailModal.value?.show()
}

function openAllNews() {
	allNewsModal.value?.show()
}

function openUpdateDetail(entry: VersionChangelog) {
	activeVersionEntry.value = entry
	allVersionsModal.value?.hide()
	updateDetailModal.value?.show()
}

function openAllVersions() {
	allVersionsModal.value?.show()
}

function formatDate(iso?: string | null) {
	if (!iso) return ''
	const parsed = dayjs(iso)
	return parsed.isValid() ? parsed.format('MMM D, YYYY') : iso
}
</script>

<template>
	<div class="solara-home-root">
		<section ref="previewStage" class="solara-hero">
			<ScenePicker />
			<div class="account-actions" :class="{ selecting: expanded }">
				<div ref="accountMenuRef" class="relative flex flex-col items-start gap-2.5">
					<!-- Not Logged In -->
					<div v-if="!selectedAccount" class="flex flex-col items-center gap-2">
						<div class="flex flex-wrap items-center gap-2.5">
							<button
								type="button"
								:disabled="loginDisabled"
								class="solara-signin-pill"
								@click="login()"
							>
								<SpinnerIcon v-if="loginDisabled" class="size-5 animate-spin text-brand shrink-0" />
								<LogInIcon v-else class="size-5 shrink-0" />
								<span class="max-w-[18rem] truncate">
									{{
										loginDisabled ? loginStageMessage || 'Signing In...' : 'Sign in with Microsoft'
									}}
								</span>
							</button>
							<button
								v-if="loginDisabled"
								type="button"
								class="inline-flex items-center gap-1.5 px-4 py-3 rounded-full text-sm font-semibold border border-solid border-surface-5 bg-surface-2/90 hover:bg-red/15 hover:border-red/40 text-secondary hover:text-red cursor-pointer transition-colors"
								@click="cancelLogin()"
							>
								<XIcon class="size-4" />
								<span>Cancel</span>
							</button>
						</div>
						<p
							v-if="loginDisabled && loginSlowWarning"
							class="m-0 text-xs text-white max-w-[24rem]"
						>
							Slow internet detected — still connecting, or click Cancel to retry anytime.
						</p>
					</div>

					<!-- Logged In: Player Name Pill + Centered Dropdown -->
					<div v-else class="relative flex flex-col items-center gap-2">
						<div v-if="loginDisabled" class="flex flex-wrap items-center justify-center gap-2">
							<span
								class="inline-flex items-center gap-2 px-4 py-1.5 rounded-full text-xs font-semibold bg-surface-2 border border-solid border-surface-5 text-contrast"
							>
								<SpinnerIcon class="size-3.5 animate-spin text-brand shrink-0" />
								<span>{{ loginStageMessage || 'Signing In...' }}</span>
							</span>
							<button
								type="button"
								class="inline-flex items-center gap-1 px-3 py-1.5 rounded-full text-xs font-semibold border border-solid border-surface-5 bg-surface-2 hover:bg-red/15 hover:text-red text-secondary cursor-pointer transition-colors"
								@click="cancelLogin()"
							>
								<XIcon class="size-3.5" />
								<span>Cancel</span>
							</button>
						</div>
						<button
							type="button"
							class="solara-account-pill"
							@click="accountMenuOpen = !accountMenuOpen"
						>
							<div class="relative shrink-0">
								<Avatar size="24px" :src="avatarUrl" class="rounded-full border border-surface-5" />
								<span
									class="absolute -bottom-0.5 -right-0.5 size-2.5 rounded-full bg-emerald-500 border-2 border-surface-2"
								/>
							</div>
							<span class="max-w-[14rem] truncate">{{
								username || selectedAccount.profile.name
							}}</span>
							<DropdownIcon
								class="size-4 transition-transform duration-200"
								:class="{ 'rotate-180': accountMenuOpen }"
							/>
						</button>

						<!-- Account Dropdown Menu (centered cleanly below pill) -->
						<Transition
							enter-active-class="transition duration-150 ease-out"
							enter-from-class="opacity-0 -translate-y-1 scale-95"
							enter-to-class="opacity-100 translate-y-0 scale-100"
							leave-active-class="transition duration-100 ease-in"
							leave-from-class="opacity-100 translate-y-0 scale-100"
							leave-to-class="opacity-0 -translate-y-1 scale-95"
						>
							<div
								v-if="accountMenuOpen"
								class="solara-account-dropdown absolute left-0 top-[calc(100%+0.65rem)] z-50 w-72 rounded-2xl border border-solid border-surface-5 bg-surface-2 p-2.5 shadow-2xl flex flex-col gap-2 text-left"
							>
								<div
									class="px-2 pt-1 pb-0.5 text-[11px] font-bold uppercase tracking-wider text-secondary"
								>
									Minecraft Accounts ({{ accounts.length }})
								</div>

								<div class="flex flex-col gap-1 max-h-48 overflow-y-auto">
									<div
										v-for="account in accounts"
										:key="account.profile.id"
										class="flex items-center justify-between gap-2 rounded-xl px-2.5 py-2 transition-colors"
										:class="
											selectedAccount.profile.id === account.profile.id
												? 'bg-brand/15 border border-solid border-brand/30'
												: 'hover:bg-surface-3 border border-solid border-transparent'
										"
									>
										<button
											type="button"
											class="flex items-center gap-2.5 bg-transparent border-0 p-0 cursor-pointer flex-1 min-w-0 text-left"
											@click="handleSelectAccount(account)"
										>
											<Avatar
												:src="getAccountAvatarUrl(account)"
												size="26px"
												class="rounded-md shrink-0"
											/>
											<span class="text-sm font-semibold text-contrast truncate">
												{{ account.profile.name }}
											</span>
											<CheckIcon
												v-if="selectedAccount.profile.id === account.profile.id"
												class="size-4 text-brand ml-auto shrink-0"
											/>
										</button>
										<button
											type="button"
											title="Remove account"
											class="p-1 rounded-lg bg-transparent border-0 text-secondary hover:text-red hover:bg-surface-4 cursor-pointer shrink-0 flex"
											@click.stop="handleRemoveAccount(account.profile.id)"
										>
											<TrashIcon class="size-3.5" />
										</button>
									</div>
								</div>

								<div class="h-px bg-surface-5 my-0.5" />

								<button
									type="button"
									:disabled="loginDisabled"
									class="w-full flex items-center gap-2.5 px-3 py-2 rounded-xl bg-transparent hover:bg-surface-3 border-0 text-sm font-semibold text-contrast cursor-pointer transition-colors disabled:opacity-50"
									@click="handleAddAccount"
								>
									<SpinnerIcon v-if="loginDisabled" class="size-4 animate-spin text-brand" />
									<UserPlusIcon v-else class="size-4 text-brand" />
									<span>Add more accounts</span>
								</button>

								<button
									type="button"
									class="w-full flex items-center gap-2.5 px-3 py-2 rounded-xl bg-transparent hover:bg-red/10 border-0 text-sm font-semibold text-red cursor-pointer transition-colors"
									@click="handleLogoutCurrent"
								>
									<LogOutIcon class="size-4" />
									<span>Logout</span>
								</button>
							</div>
						</Transition>
					</div>
				</div>
				<button
					v-if="!loginDisabled"
					class="preview-control"
					:aria-label="previewOpen ? 'Hide skin' : 'Show skin'"
					type="button"
					:aria-pressed="previewOpen"
					@click="togglePreview"
				>
					<EyeOffIcon v-if="previewOpen" class="size-4" />
					<EyeIcon v-else class="size-4" />
					<span>{{ previewOpen ? 'Hide skin' : 'Show skin' }}</span>
				</button>
			</div>

			<div class="hero-stage" :class="{ 'no-skin': !previewOpen }">
				<div class="hero-main-col">
					<!-- Welcome Back Greeting (from user's Home design) -->
					<div class="welcome-banner">
						<div class="welcome-heading">
							Welcome Back, <span>{{ username || 'Player' }}</span>
						</div>
						<p class="welcome-subtitle">Good To See You Back :]</p>
					</div>

					<!-- Selected Instance Launch Deck -->
					<div v-if="selected" :key="selected.id" class="launch-copy">
						<div class="edition">Minecraft <span>Java Edition</span></div>
						<h1 :title="selected.name">{{ selected.name }}</h1>
						<div class="instance-meta">
							<span>{{ formatLoaderName(selected.loader) }} {{ selected.game_version }}</span>
							<span v-if="formatPlaytime(selected)">{{ formatPlaytime(selected) }} played</span>
							<span v-if="isInstanceRunning(selected.id)" class="live">Running</span>
						</div>
						<div class="play-controls">
							<div
								ref="selector"
								class="play-split"
								:class="{ running: isInstanceRunning(selected.id) }"
							>
								<button
									type="button"
									class="play-main"
									:disabled="!canLaunch(selected)"
									@click="handleToggleInstance(selected)"
								>
									<SpinnerIcon v-if="isInstanceLaunching(selected.id)" class="animate-spin" />
									<StopCircleIcon v-else-if="isInstanceRunning(selected.id)" />
									<PlayIcon v-else class="fill-current" />
									{{ playLabel(selected) }}
								</button>
								<button
									ref="heroButton"
									type="button"
									class="choose-instance"
									aria-label="Choose instance"
									:aria-expanded="expanded"
									title="Choose instance"
									@click="expanded = !expanded"
								>
									<DropdownIcon />
								</button>
								<Transition name="menu">
									<div
										v-if="expanded"
										class="instance-list"
										aria-label="Available instances"
										@focusout="
											(event) => {
												if (event.relatedTarget && !selector?.contains(event.relatedTarget as Node))
													expanded = false
											}
										"
									>
										<button
											v-for="item in sortedInstances"
											:key="item.id"
											type="button"
											:aria-pressed="selected.id === item.id"
											@click="selectInstance(item.id)"
										>
											<img :src="getInstanceIconUrl(item.icon_path) || biomeCover(item.id)" alt="" />
											<span class="truncate"
												>{{ item.name
												}}<small
													>{{ formatLoaderName(item.loader) }} · {{ item.game_version }}</small
												></span
											>
											<CheckIcon v-if="selected.id === item.id" class="size-4 ml-auto text-brand" />
										</button>
									</div>
								</Transition>
							</div>
							<button
								type="button"
								class="tool"
								title="Manage instance"
								aria-label="Manage instance"
								@click="openInstancePage(selected.id)"
							>
								<SettingsIcon />
							</button>
							<button
								type="button"
								class="tool"
								title="Open folder"
								aria-label="Open folder"
								@click="showInstanceInFolder(selected.id).catch(handleError)"
							>
								<FolderOpenIcon />
							</button>
						</div>
					</div>
					<div v-else class="launch-copy">
						<div class="edition">Minecraft <span>Java Edition</span></div>
						<h1>Welcome to Solara</h1>
						<p v-if="!instancesQuery.isPending.value">
							Create an instance or pick a modpack to get started.
						</p>
						<div class="play-controls">
							<button type="button" class="hero-cta-primary" @click="showCreationModal?.()">
								<PlusIcon class="size-4" />
								<span>Create Instance</span>
							</button>
							<button
								type="button"
								class="hero-cta-secondary"
								@click="router.push('/browse/modpack')"
							>
								<PackageIcon class="size-4" />
								<span>Browse Modpacks</span>
							</button>
						</div>
					</div>
				</div>

				<!-- Right: Live 3D Animated Player Skin (always visible when open & active) -->
				<div v-if="previewOpen" class="preview-player">
					<SkinPreviewRenderer
						v-if="shouldRenderHeroSkin"
						:texture-src="heroSkinTexture"
						:ears-texture-src="equippedSkin?.texture"
						:cape-src="heroCapeTexture"
						:variant="heroSkinVariant"
						:nametag="username || undefined"
						framing="modal"
						:initial-rotation="-Math.PI / 9"
						:animation-config="heroAnimationConfig"
						class="h-full w-full"
					/>
					<div v-else class="preview-fallback">
						<Avatar :src="avatarUrl" size="92px" class="rounded-2xl border border-white/20" />
						<span>{{ username || 'Player' }}</span>
					</div>
				</div>
			</div>

			<div class="hero-scroll-cue">
				<button type="button" class="scroll-cue-btn" @click="scrollToBelowFold">
					<span>Scroll down for Instances, News &amp; Updates</span>
					<ChevronDownIcon class="size-4" />
				</button>
			</div>
		</section>

		<section class="play-shelf">
			<header v-if="visibleInstances.length" class="shelf-heading">
				<h2>My instances</h2>
				<div class="shelf-filters">
					<button type="button" :aria-pressed="filter === 'recent'" @click="filter = 'recent'">
						Recent
					</button>
					<button
						type="button"
						:aria-pressed="filter === 'favorites'"
						@click="filter = 'favorites'"
					>
						<StarIcon class="size-3.5" /> Favorites
					</button>
				</div>
				<button class="text-action ml-auto" type="button" @click="router.push('/library')">
					View library <ChevronRightIcon class="size-4" />
				</button>
			</header>
			<TransitionGroup v-if="recentInstances.length" :css="false" move-class="shelf-move" tag="div" class="play-grid">
				<article
					v-for="(inst, index) in recentInstances"
					:key="inst.id"
					:style="{ '--order': index }"
					class="solara-quickplay-card"
					:class="{ current: inst.id === selected?.id }"
				>
					<button
						type="button"
						class="landscape"
						:aria-label="'Select ' + inst.name"
						:title="'Show ' + inst.name + ' on Home'"
						:aria-pressed="selected?.id === inst.id"
						@click="selectInstance(inst.id)"
					>
						<CoverPrint :id="inst.id" />
						<span v-if="isInstanceRunning(inst.id)" class="status-tag">Running</span>
						<span v-else-if="inst.id === selected?.id" class="status-tag"
							><CheckIcon class="size-3" /> Selected</span
						>
					</button>
					<FavoriteButton class="quick-star" :instance="inst" />
					<div class="card-foot">
						<button
							type="button"
							class="card-name"
							:title="inst.name + ' · ' + formatLastPlayed(inst)"
							@click="openInstancePage(inst.id)"
						>
							<img
								v-if="inst.icon_path"
								:src="getInstanceIconUrl(inst.icon_path) ?? undefined"
								alt=""
							/>
							<span class="min-w-0">
								<strong>{{ inst.name }}</strong>
								<small>{{ formatLoaderName(inst.loader) }} · {{ inst.game_version }}</small>
							</span>
						</button>
						<button
							type="button"
							class="quick-play"
							:disabled="!canLaunch(inst)"
							:aria-label="playLabel(inst)"
							:title="playLabel(inst)"
							:class="{ running: isInstanceRunning(inst.id) }"
							@click="handleToggleInstance(inst)"
						>
							<SpinnerIcon v-if="isInstanceLaunching(inst.id)" class="animate-spin" />
							<StopCircleIcon v-else-if="isInstanceRunning(inst.id)" />
							<PlayIcon v-else class="fill-current" />
						</button>
					</div>
				</article>
			</TransitionGroup>
			<div v-else-if="visibleInstances.length" class="no-stars">
				<StarIcon class="size-5" /> Star an instance to keep it here.
				<button class="text-action" @click="filter = 'recent'">See recent instances</button>
			</div>
			<!-- Inviting Empty State when no instances exist yet -->
			<div v-else-if="instancesQuery.isPending.value" class="text-secondary py-5" role="status">
				Loading instances…
			</div>
			<div v-else-if="instancesQuery.isError.value" class="flex gap-3 items-center" role="alert">
				Couldn’t load your instances.
				<Button @click="instancesQuery.refetch()">Retry</Button>
			</div>
			<div
				v-else
				class="solara-empty-launchpad rounded-2xl border border-solid border-surface-5 bg-surface-2/80 p-6 md:p-7 flex flex-col lg:flex-row items-start sm:items-center justify-between gap-5"
			>
				<div class="flex items-center gap-4 min-w-0">
					<div
						class="size-12 rounded-2xl bg-brand/12 border border-solid border-brand/25 text-brand flex items-center justify-center shrink-0"
					>
						<PlayIcon class="size-5" />
					</div>
					<div class="flex flex-col gap-1 min-w-0">
						<h3 class="m-0 text-base font-extrabold text-contrast">Create your first instance</h3>
						<p class="m-0 text-xs text-secondary leading-relaxed">
							Create a custom Fabric, Forge, NeoForge, or Vanilla instance, or install a community
							modpack.
						</p>
					</div>
				</div>
				<div class="flex flex-wrap items-center gap-2.5 shrink-0">
					<Button color="brand" @click="showCreationModal?.()">
						<PlusIcon />
						Create Instance
					</Button>
					<Button type="outlined" @click="router.push('/browse/modpack')">
						<PackageIcon />
						Browse Modpacks
					</Button>
				</div>
			</div>
		</section>
		<div id="solara-below-fold" class="home-bottom">
			<!-- All News from Solara (Editorial bento: 1 lead + 4 crisp stacked items, See all news -> last 30) -->
			<section class="home-section">
				<div class="shelf-heading">
					<div class="section-title-stack">
						<h2>All News from Solara</h2>
						<p>Latest announcements, release highlights, and community notes</p>
					</div>
					<button class="text-action pill-action ml-auto" type="button" @click="openAllNews">
						See all news <ChevronRightIcon class="size-4" />
					</button>
				</div>
				<div v-if="leadNewsItem" class="news-bento">
					<article
						class="solara-news-lead"
						tabindex="0"
						role="button"
						@click="openNewsDetail(leadNewsItem)"
						@keydown.enter.prevent="openNewsDetail(leadNewsItem)"
					>
						<div class="news-card-top">
							<span class="version-pill latest">{{ leadNewsItem.publicVersion }}</span>
							<span class="latest-tag">Latest</span>
							<span class="date-label ml-auto">{{ formatDate(leadNewsItem.date) }}</span>
						</div>
						<h3>{{ leadNewsItem.title }}</h3>
						<p>{{ leadNewsItem.summary }}</p>
						<div v-if="leadNewsItem.bullets.length > 1" class="lead-bullets">
							<span v-for="(bullet, bIdx) in leadNewsItem.bullets.slice(1, 3)" :key="bIdx">
								{{ bullet }}
							</span>
						</div>
						<div class="card-more">
							<span>Read more</span>
							<ChevronRightIcon class="size-4" />
						</div>
					</article>
					<div class="news-side-list">
						<article
							v-for="item in secondaryNewsItems"
							:key="item.id"
							class="solara-news-row"
							tabindex="0"
							role="button"
							@click="openNewsDetail(item)"
							@keydown.enter.prevent="openNewsDetail(item)"
						>
							<span class="version-pill">{{ item.publicVersion }}</span>
							<div class="news-row-copy">
								<strong>{{ item.title }}</strong>
								<small>{{ item.summary }}</small>
							</div>
							<span class="date-label news-row-date">{{ formatDate(item.date) }}</span>
							<ChevronRightIcon class="size-4 row-arrow" />
						</article>
					</div>
				</div>
			</section>

			<!-- All Updates of Solara Launcher (Clean paginated 4-card grid, zero raw scrollbar) -->
			<section class="home-section">
				<div class="shelf-heading">
					<div class="section-title-stack">
						<h2>All updates of Solara Launcher</h2>
						<p>Browse recent builds, added features, and bug fixes</p>
					</div>
					<div class="flex items-center gap-3 ml-auto">
						<div class="updates-pager" role="group" aria-label="Updates pages">
							<button
								type="button"
								class="strip-nav-btn"
								:disabled="updatesPage === 0"
								aria-label="Previous updates"
								@click="changeUpdatesPage(-1)"
							>
								<ChevronLeftIcon class="size-4" />
							</button>
							<span class="pager-count">{{ updatesPage + 1 }} / {{ totalUpdatesPages }}</span>
							<button
								type="button"
								class="strip-nav-btn"
								:disabled="updatesPage >= totalUpdatesPages - 1"
								aria-label="Next updates"
								@click="changeUpdatesPage(1)"
							>
								<ChevronRightIcon class="size-4" />
							</button>
						</div>
						<button class="text-action pill-action" type="button" @click="openAllVersions">
							<ClockIcon class="size-4" /> All version history
						</button>
					</div>
				</div>
				<div class="updates-card-grid">
					<article
						v-for="release in visibleUpdateCards"
						:key="release.version"
						class="solara-update-card"
						:class="{ latest: release.isLatest }"
						tabindex="0"
						role="button"
						@click="openUpdateDetail(release)"
						@keydown.enter.prevent="openUpdateDetail(release)"
					>
						<div class="update-card-top">
							<span class="version-pill" :class="{ latest: release.isLatest }">
								{{ release.version }}
							</span>
							<span v-if="release.isLatest" class="latest-tag">Latest</span>
							<span class="date-label ml-auto">{{ formatDate(release.date) }}</span>
						</div>
						<h3>{{ release.title }}</h3>
						<ul>
							<li v-if="release.featuresAdded[0]">{{ release.featuresAdded[0] }}</li>
							<li v-if="release.issuesFixed[0]">{{ release.issuesFixed[0] }}</li>
						</ul>
						<div class="card-more">
							<span>View details</span>
							<ChevronRightIcon class="size-3.5" />
						</div>
					</article>
				</div>
			</section>

			<!-- Quick Launchpad / Shortcuts -->
			<section class="home-section">
				<div class="shelf-heading">
					<div class="section-title-stack">
						<h2>Quick Launchpad</h2>
						<p>Jump straight to modpacks, new instances, skins, or launcher settings</p>
					</div>
				</div>
				<div class="shortcut-grid">
					<button
						v-for="pad in shortcuts"
						:key="pad.id"
						type="button"
						class="solara-launchpad-tile"
						@click="pad.action()"
					>
						<div class="tile-icon" :class="pad.accentClass">
							<component :is="pad.icon" />
						</div>
						<div class="tile-copy">
							<strong>{{ pad.title }}</strong>
							<small>{{ pad.description }}</small>
						</div>
						<ChevronRightIcon class="tile-arrow size-4" />
					</button>
				</div>
			</section>
		</div>

		<!-- ============================================================
		     MODALS: News Detail, See All News (Last 30), Update Detail, All Version History (Last 30)
		     ============================================================ -->

		<!-- News Detail Modal -->
		<NewModal
			ref="newsDetailModal"
			:header="activeNewsItem?.title || 'Solara News'"
			max-width="640px"
		>
			<div v-if="activeNewsItem" class="flex flex-col gap-4 w-full max-w-[36rem]">
				<div class="flex items-center gap-2 text-xs text-secondary">
					<span class="px-2 py-0.5 rounded bg-brand/15 text-brand font-bold">
						{{ activeNewsItem.publicVersion }}
					</span>
					<span>{{ formatDate(activeNewsItem.date) }}</span>
					<span>•</span>
					<span>{{ activeNewsItem.channel }}</span>
				</div>

				<div
					class="rounded-xl border border-solid border-surface-5 bg-surface-3 p-4 max-h-[50vh] overflow-y-auto"
				>
					<ul
						v-if="activeNewsItem.bullets.length > 0"
						class="m-0 pl-5 space-y-2 text-sm text-primary"
					>
						<li v-for="(bullet, idx) in activeNewsItem.bullets" :key="idx">
							{{ bullet }}
						</li>
					</ul>
					<p v-else class="m-0 text-sm text-primary whitespace-pre-wrap leading-relaxed">
						{{ activeNewsItem.notes }}
					</p>
				</div>

				<div class="flex items-center justify-end gap-2 pt-1">
					<a
						v-if="activeNewsItem.path"
						:href="activeNewsItem.path"
						target="_blank"
						rel="noreferrer"
						class="inline-flex items-center gap-1.5 px-4 py-2 rounded-xl border border-solid border-surface-5 bg-surface-3 hover:bg-surface-4 text-sm font-semibold text-contrast no-underline transition-colors"
					>
						<ExternalIcon class="size-4" />
						<span>Open on GitHub</span>
					</a>
					<Button color="brand" @click="newsDetailModal?.hide()">Close</Button>
				</div>
			</div>
		</NewModal>

		<!-- See All News Modal (Last 30 Only) -->
		<NewModal ref="allNewsModal" header="All News from Solara" max-width="760px">
			<div class="flex flex-col gap-3 w-full max-w-[44rem]">
				<p class="text-xs text-secondary m-0">
					Showing the latest {{ allNewsItems.length }} news updates (last 30 only).
				</p>
				<div class="flex flex-col gap-2.5 max-h-[60vh] overflow-y-auto pr-1">
					<div
						v-for="item in allNewsItems"
						:key="item.id"
						class="rounded-xl border border-solid border-surface-5 bg-surface-3 hover:border-brand/50 p-3.5 flex items-center justify-between gap-4 cursor-pointer transition-colors"
						@click="openNewsDetail(item)"
					>
						<div class="flex flex-col gap-1 min-w-0">
							<div class="flex items-center gap-2">
								<span class="px-2 py-0.5 rounded text-[11px] font-bold bg-brand/15 text-brand">
									{{ item.publicVersion }}
								</span>
								<span class="text-sm font-bold text-contrast truncate">{{ item.title }}</span>
							</div>
							<p class="text-xs text-secondary m-0 line-clamp-2">
								{{ item.summary }}
							</p>
						</div>
						<div class="flex flex-col items-end gap-1 shrink-0">
							<span class="text-[11px] text-secondary">{{ formatDate(item.date) }}</span>
							<span class="text-xs font-bold text-brand">Read more</span>
						</div>
					</div>
				</div>
				<div class="flex justify-end pt-1">
					<Button type="outlined" @click="allNewsModal?.hide()">Close</Button>
				</div>
			</div>
		</NewModal>

		<!-- Single Update Changelog Detail Modal -->
		<NewModal
			ref="updateDetailModal"
			:header="
				activeVersionEntry ? `Solara Launcher ${activeVersionEntry.version}` : 'Update Changelog'
			"
			max-width="680px"
		>
			<div v-if="activeVersionEntry" class="flex flex-col gap-4 w-full max-w-[40rem]">
				<div class="flex flex-wrap items-center gap-2">
					<span
						class="px-2.5 py-0.5 rounded-md text-xs font-black bg-brand text-[var(--color-accent-contrast)]"
					>
						{{ activeVersionEntry.version }}
					</span>
					<span class="text-base font-bold text-contrast">{{ activeVersionEntry.title }}</span>
					<span class="text-xs text-secondary ml-auto">
						{{ activeVersionEntry.date }} • {{ activeVersionEntry.channel }}
					</span>
				</div>

				<div class="flex flex-col gap-3 max-h-[55vh] overflow-y-auto pr-1">
					<div class="rounded-xl border border-solid border-surface-5 bg-surface-3 p-3.5">
						<h4 class="text-xs font-bold uppercase tracking-wider text-contrast m-0 mb-2">
							Features Added
						</h4>
						<ul class="m-0 pl-4 space-y-1.5 text-xs text-primary list-disc">
							<li v-for="(feat, i) in activeVersionEntry.featuresAdded" :key="i">
								{{ feat }}
							</li>
						</ul>
					</div>

					<div class="rounded-xl border border-solid border-surface-5 bg-surface-3 p-3.5">
						<h4 class="text-xs font-bold uppercase tracking-wider text-contrast m-0 mb-2">
							Issues Fixed
						</h4>
						<ul class="m-0 pl-4 space-y-1.5 text-xs text-primary list-disc">
							<li v-for="(fix, i) in activeVersionEntry.issuesFixed" :key="i">
								{{ fix }}
							</li>
						</ul>
					</div>

					<div class="rounded-xl border border-solid border-surface-5 bg-surface-3 p-3.5">
						<h4 class="text-xs font-bold uppercase tracking-wider text-contrast m-0 mb-2">
							Coming up
						</h4>
						<ul class="m-0 pl-4 space-y-1.5 text-xs text-primary list-disc">
							<li v-for="(fut, i) in activeVersionEntry.futureUpdates" :key="i">
								{{ fut }}
							</li>
						</ul>
					</div>
				</div>

				<div class="flex justify-end pt-1">
					<Button color="brand" @click="updateDetailModal?.hide()">Close</Button>
				</div>
			</div>
		</NewModal>

		<!-- All Version History Modal (Last 30 Only) -->
		<NewModal ref="allVersionsModal" header="All Version History" max-width="780px">
			<div class="flex flex-col gap-3 w-full max-w-[46rem]">
				<p class="text-xs text-secondary m-0">Latest {{ allVersionUpdates.length }} releases</p>
				<div class="flex flex-col gap-2.5 max-h-[60vh] overflow-y-auto pr-1">
					<div
						v-for="release in allVersionUpdates"
						:key="release.version"
						class="rounded-xl border border-solid border-surface-5 bg-surface-3 hover:border-brand/50 p-3.5 flex items-center justify-between gap-4 cursor-pointer transition-colors"
						@click="openUpdateDetail(release)"
					>
						<div class="flex flex-col gap-1 min-w-0">
							<div class="flex items-center gap-2">
								<span
									class="px-2 py-0.5 rounded text-xs font-black"
									:class="
										release.isLatest
											? 'bg-brand text-[var(--color-accent-contrast)]'
											: 'bg-surface-4 text-contrast'
									"
								>
									{{ release.version }}
								</span>
								<span class="text-sm font-bold text-contrast truncate">{{ release.title }}</span>
							</div>
							<p class="text-xs text-secondary m-0 line-clamp-1">
								{{ release.featuresAdded[0] || release.issuesFixed[0] }}
							</p>
						</div>
						<div class="flex flex-col items-end gap-1 shrink-0">
							<span class="text-[11px] text-secondary">{{ release.date }}</span>
							<span class="text-xs font-bold text-brand">View changelog</span>
						</div>
					</div>
				</div>
				<div class="flex justify-end pt-1">
					<Button type="outlined" @click="allVersionsModal?.hide()">Close</Button>
				</div>
			</div>
		</NewModal>
	</div>
</template>

<style scoped lang="scss" src="./home.scss"></style>
