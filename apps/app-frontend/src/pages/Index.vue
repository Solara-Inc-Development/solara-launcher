<script setup lang="ts">
import {
	CheckIcon,
	ChevronDownIcon,
	ChevronLeftIcon,
	ChevronRightIcon,
	ClockIcon,
	DropdownIcon,
	ExternalIcon,
	HomeIcon,
	LibraryIcon,
	LogInIcon,
	LogOutIcon,
	PackageIcon,
	PaletteIcon,
	PlayIcon,
	PlusIcon,
	SettingsIcon,
	SolaraIcon,
	SpinnerIcon,
	StopCircleIcon,
	TrashIcon,
	UserPlusIcon,
	XIcon,
} from '@modrinth/assets'
import { Avatar, Button, injectNotificationManager, NewModal, SkinPreviewRenderer } from '@modrinth/ui'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import dayjs from 'dayjs'
import { computed, inject, onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue'
import { useRouter } from 'vue-router'

import defaultSteveSkin from '@/assets/skins/steve.png'
import { useAppEvent } from '@/composables/use-app-event'
import { handleSevereError } from '@/composables/use-error.js'
import { product } from '@/config'
import { useHiddenInstances } from '@/features/library/hidden-instances/use-hidden-instances'
import { useMinecraftAccounts } from '@/features/minecraft-accounts/use-minecraft-accounts'
import {
	bootstrapReleasesQueryOptions,
	newsArticlesQueryOptions,
	type ReleaseNews,
	type SolaraNewsItem,
} from '@/features/news/queries'
import { injectSettingsActions } from '@/features/settings/settings-actions'
import { getInstanceIconUrl, kill as killInstance, run as runInstance } from '@/helpers/instance'
import { get_all as getRunningProcesses } from '@/helpers/process'
import type { GameInstance } from '@/helpers/types'
import { VERIFIED_VERSION_HISTORY, type VersionChangelog } from '@/helpers/version-history'
import { instanceKeys, instanceListQueryOptions } from '@/pages/instance/query-options'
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
	if (
		accountMenuOpen.value &&
		accountMenuRef.value &&
		!accountMenuRef.value.contains(event.target as Node)
	) {
		accountMenuOpen.value = false
	}
}

function handleEscapeKey(event: KeyboardEvent) {
	if (event.key === 'Escape' && accountMenuOpen.value) {
		accountMenuOpen.value = false
	}
}

// Detect WebGL support so 3D skin viewer never crashes on software-only environments
const webglSupported = ref(true)
function checkWebGLSupport(): boolean {
	try {
		const canvas = document.createElement('canvas')
		const gl = canvas.getContext('webgl2') || canvas.getContext('webgl')
		return Boolean(gl)
	} catch {
		return false
	}
}

const router = useRouter()
const queryClient = useQueryClient()
const { handleError } = injectNotificationManager()
const showCreationModal = inject<(() => void) | undefined>('showCreationModal', undefined)
const settingsActions = injectSettingsActions(null)

// --- Jump Back In (Real Instances + Running Processes) ---
const instancesQuery = useQuery(instanceListQueryOptions())
const { hiddenIds } = useHiddenInstances()
const runningInstanceIds = ref<string[]>([])
const launchingInstanceIds = ref<Set<string>>(new Set())

async function refreshRunningProcesses() {
	try {
		const list = ((await getRunningProcesses()) ?? []) as Array<{ instance_id: string }>
		runningInstanceIds.value = list.map((p) => p.instance_id)
	} catch {
		// Non-fatal in preview or offline environments
	}
}

useAppEvent('instance', () => {
	void queryClient.invalidateQueries({ queryKey: instanceKeys.list() })
})

useAppEvent('process', () => {
	void refreshRunningProcesses()
})

const visibleInstances = computed<GameInstance[]>(() =>
	((instancesQuery.data.value ?? []) as GameInstance[]).filter(
		(inst) => !hiddenIds.value.has(inst.id),
	),
)

const recentInstances = computed<GameInstance[]>(() =>
	[...visibleInstances.value]
		.sort((a, b) => {
			const aRunning = runningInstanceIds.value.includes(a.id) ? 1 : 0
			const bRunning = runningInstanceIds.value.includes(b.id) ? 1 : 0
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
		})
		.slice(0, 4),
)

const runningCount = computed(() => runningInstanceIds.value.length)

function isInstanceRunning(id: string): boolean {
	return runningInstanceIds.value.includes(id)
}

function isInstanceLaunching(id: string): boolean {
	return launchingInstanceIds.value.has(id)
}

function formatLoaderName(loader: string): string {
	const normalized = (loader || 'vanilla').toLowerCase()
	if (normalized === 'neoforge') return 'NeoForge'
	return normalized.charAt(0).toUpperCase() + normalized.slice(1)
}

function getLoaderBadgeClass(loader: string): string {
	const normalized = (loader || 'vanilla').toLowerCase()
	if (normalized === 'fabric') return 'bg-amber-500/15 text-amber-500 border-amber-500/25'
	if (normalized === 'forge') return 'bg-sky-500/15 text-sky-500 border-sky-500/25'
	if (normalized === 'neoforge') return 'bg-orange-500/15 text-orange-500 border-orange-500/25'
	if (normalized === 'quilt') return 'bg-purple-500/15 text-purple-500 border-purple-500/25'
	return 'bg-emerald-500/15 text-emerald-500 border-emerald-500/25'
}

function formatLastPlayed(inst: GameInstance): string {
	if (isInstanceRunning(inst.id)) return 'Playing now'
	if (!inst.last_played) return 'Ready to play'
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
	const totalSeconds = (inst.submitted_time_played || 0) + (inst.recent_time_played || 0)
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
		title: 'Modpack Installer',
		description: 'Browse & install Modrinth and CurseForge modpacks.',
		icon: PackageIcon,
		accentClass: 'solara-pad-cyan',
		action: () => void router.push('/browse/modpack'),
	},
	{
		id: 'create',
		title: 'Create Instance',
		description: 'Build a Fabric, Forge, NeoForge, Quilt, or Vanilla profile.',
		icon: PlusIcon,
		accentClass: 'solara-pad-emerald',
		action: () => showCreationModal?.(),
	},
	{
		id: 'skins',
		title: 'Skin Studio',
		description: 'Customize your 3D Minecraft skin, animations, and capes.',
		icon: PaletteIcon,
		accentClass: 'solara-pad-amber',
		action: () => void router.push('/skins'),
	},
	{
		id: 'settings',
		title: 'Launcher Settings',
		description: 'Switch White or OLED theme, Java, RAM, and Discord RPC.',
		icon: SettingsIcon,
		accentClass: 'solara-pad-blue',
		action: () => settingsActions?.openSettings(),
	},
] as const

onMounted(() => {
	webglSupported.value = checkWebGLSupport()
	void refreshRunningProcesses()
	document.addEventListener('click', handleDocumentClick)
	document.addEventListener('keydown', handleEscapeKey)
})

onBeforeUnmount(() => {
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

function scrollToBelowFold() {
	const el = document.getElementById('solara-below-fold')
	if (el) {
		el.scrollIntoView({ behavior: 'smooth', block: 'start' })
	}
}

// --- News (last 30 max) ---
const newsQuery = useQuery(newsArticlesQueryOptions())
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
	const live = newsQuery.data.value ?? []
	const source = live.length > 0 ? live : fallbackNewsItems.value
	return source.slice(0, 30)
})

const featuredNewsItems = computed(() => allNewsItems.value.slice(0, 5))

// --- Version History / Updates (last 30 max) ---
function parseBootstrapReleaseToChangelog(release: ReleaseNews, isLatest: boolean): VersionChangelog {
	const raw = (release.notes ?? '').trim()
	const lines = raw
		.split('\n')
		.map((line) => line.trim())
		.filter((line) => line.length > 0 && !line.startsWith('Updater-signed Windows testing preview'))

	let title = `Solara Launcher ${release.publicVersion}`
	const featuresAdded: string[] = []
	const issuesFixed: string[] = []
	const futureUpdates: string[] = []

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
		if (title === `Solara Launcher ${release.publicVersion}`) {
			const cleanHeading = line.replace(/^#{1,6}\s+/, '').trim()
			if (cleanHeading.length >= 6 && cleanHeading.length <= 96) {
				title = cleanHeading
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

	return merged.slice(0, 30).map((entry, idx) => ({
		...entry,
		isLatest: idx === 0,
	}))
})

// Horizontal scroll controls for Updates strip
const updatesStripRef = ref<HTMLElement | null>(null)
function scrollUpdatesStrip(direction: -1 | 1) {
	const el = updatesStripRef.value
	if (!el) return
	el.scrollBy({ left: direction * 340, behavior: 'smooth' })
}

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
	<div class="solara-home-root w-full flex flex-col pb-16">
		<!-- ============================================================
		     1. ABOVE-THE-FOLD HERO (Full Initial Screen)
		     Centered premium Welcome + Sign In / Account Pill
		     3D Animated Player Skin pinned all the way to the right side
		     ============================================================ -->
		<section
			class="solara-hero relative w-full min-h-[calc(100vh-4.75rem)] flex flex-col justify-between overflow-x-clip px-6 md:px-10 py-8 md:py-10"
		>
			<!-- Subtle ambient premium backdrop glow -->
			<div class="solara-hero-ambient pointer-events-none absolute inset-0" />

			<!-- Main Hero Stage -->
			<div
				class="relative z-30 flex-1 w-full flex flex-col lg:flex-row items-center justify-center my-auto gap-8"
			>
				<!-- DEAD-CENTER Beautified Welcome Block with Floating Solara Logo Above -->
				<div
					class="solara-welcome-center relative z-20 flex flex-col items-center text-center justify-center gap-5 mx-auto w-full max-w-[30rem] xl:max-w-[34rem]"
				>
					<!-- Animated Solara Logo directly above Welcome -->
					<div class="solara-hero-logo-stage relative size-[5.5rem] xl:size-[6.25rem] flex items-center justify-center select-none">
						<div class="solara-logo-aura pointer-events-none absolute -inset-3 rounded-full" />
						<div class="solara-logo-float relative z-10 size-[4.5rem] xl:size-[5.25rem] flex items-center justify-center">
							<SolaraIcon class="size-full block" />
						</div>
					</div>

					<div
						class="solara-eyebrow inline-flex items-center gap-2 px-4 py-1 rounded-full text-[11px] font-bold uppercase tracking-[0.2em] bg-surface-2/85 text-brand backdrop-blur-md"
					>
						<span class="size-1.5 rounded-full bg-brand animate-pulse" />
						<span>Solara Launcher</span>
					</div>

					<div class="flex flex-col items-center gap-2 w-full">
						<h1
							class="text-4xl sm:text-5xl xl:text-[3.65rem] font-black text-contrast tracking-tight leading-[1.06] m-0"
						>
							<span class="solara-welcome-lead block">Welcome Back,</span>
							<span
								class="solara-username-text block mt-1.5 max-w-full truncate px-2 pb-1"
							>
								{{ username || 'Player' }}
							</span>
						</h1>

						<span class="solara-welcome-divider block h-[2.5px] w-16 rounded-full my-1" />

						<p
							class="solara-greeting-text text-base sm:text-lg xl:text-xl text-secondary font-medium tracking-wide m-0"
						>
							Good To See You Back :]
						</p>
					</div>

					<!-- Centered Sign In Pill (logged out) OR Player Name + Dropdown Pill (logged in) -->
					<div ref="accountMenuRef" class="relative mt-2 flex flex-col items-center gap-2.5">
						<!-- Not Logged In -->
						<div v-if="!selectedAccount" class="flex flex-col items-center gap-2">
							<div class="flex flex-wrap items-center justify-center gap-2.5">
								<button
									type="button"
									:disabled="loginDisabled"
									class="solara-signin-pill inline-flex items-center justify-center gap-3 px-8 py-3.5 rounded-full text-base font-bold bg-surface-2/90 hover:bg-surface-3 text-contrast cursor-pointer backdrop-blur-md disabled:opacity-80 disabled:cursor-wait"
									@click="login()"
								>
									<SpinnerIcon v-if="loginDisabled" class="size-5 animate-spin text-brand shrink-0" />
									<LogInIcon v-else class="size-5 text-brand shrink-0" />
									<span class="max-w-[18rem] truncate">
										{{ loginDisabled ? loginStageMessage || 'Signing In...' : 'Sign In' }}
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
								class="m-0 text-xs text-secondary max-w-[24rem]"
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
								class="solara-account-pill inline-flex items-center gap-3 pl-3 pr-5 py-2.5 rounded-full text-base font-bold bg-surface-2/90 hover:bg-surface-3 text-contrast cursor-pointer backdrop-blur-md"
								@click="accountMenuOpen = !accountMenuOpen"
							>
								<div class="relative shrink-0">
									<Avatar
										size="34px"
										:src="avatarUrl"
										class="rounded-full border border-surface-5"
									/>
									<span
										class="absolute -bottom-0.5 -right-0.5 size-2.5 rounded-full bg-emerald-500 border-2 border-surface-2"
									/>
								</div>
								<span class="max-w-[14rem] truncate">{{ selectedAccount.profile.name }}</span>
								<DropdownIcon
									class="size-4 text-secondary transition-transform duration-200"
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
									class="absolute left-1/2 -translate-x-1/2 top-[calc(100%+0.65rem)] z-50 w-72 rounded-2xl border border-solid border-surface-5 bg-surface-2 p-2.5 shadow-2xl flex flex-col gap-2 text-left"
								>
									<div class="px-2 pt-1 pb-0.5 text-[11px] font-bold uppercase tracking-wider text-secondary">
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
				</div>

				<!-- FAR-RIGHT SIDE: 3D Animated Player Skin pinned cleanly to the right edge -->
				<div
					class="solara-skin-dock relative lg:absolute lg:right-0 xl:right-2 lg:top-1/2 lg:-translate-y-1/2 z-10 flex flex-col items-center justify-center"
				>
					<div
						class="solara-skin-stage relative w-[15.5rem] xl:w-[18.5rem] h-[24rem] xl:h-[29rem] flex items-center justify-center"
					>
						<div class="solara-skin-glow pointer-events-none absolute inset-4 rounded-full" />

						<SkinPreviewRenderer
							v-if="webglSupported"
							:texture-src="heroSkinTexture"
							:ears-texture-src="equippedSkin?.texture"
							:cape-src="heroCapeTexture"
							:variant="heroSkinVariant"
							:nametag="username || undefined"
							framing="modal"
							:initial-rotation="-Math.PI / 9"
							:animation-config="heroAnimationConfig"
							class="h-full w-full relative z-10"
						/>

						<div
							v-else
							class="relative z-10 flex flex-col items-center justify-center gap-3 p-6 rounded-3xl border border-solid border-surface-5 bg-surface-2/80"
						>
							<Avatar :src="avatarUrl" size="112px" class="rounded-2xl border border-surface-5" />
							<span class="text-sm font-bold text-contrast">{{ username || 'Player' }}</span>
						</div>
					</div>
				</div>
			</div>

			<!-- Scroll Cue at bottom of first screen -->
			<div class="relative z-10 flex justify-center pt-2">
				<button
					type="button"
					class="inline-flex items-center gap-2 px-4 py-1.5 rounded-full bg-surface-2/50 hover:bg-surface-2 border border-solid border-surface-5/60 hover:border-brand/40 text-xs font-semibold text-secondary hover:text-contrast cursor-pointer transition-all"
					@click="scrollToBelowFold"
				>
					<span>Scroll down to Play, News &amp; Updates</span>
					<ChevronDownIcon class="size-4 text-brand animate-bounce" />
				</button>
			</div>
		</section>

		<!-- ============================================================
		     2. BELOW THE FOLD (# After player or user scrolls down)
		     ============================================================ -->
		<div
			id="solara-below-fold"
			class="w-full max-w-6xl mx-auto px-6 md:px-10 flex flex-col gap-12 pt-10 border-0 border-t border-solid border-surface-5"
		>
			<!-- Section 0: Jump Back In (Quick-Play Instances) -->
			<section class="flex flex-col gap-4">
				<div class="flex flex-wrap items-center justify-between gap-3">
					<div class="flex flex-wrap items-center gap-2.5">
						<h2 class="text-xl md:text-2xl font-extrabold text-contrast tracking-tight m-0">
							Jump Back In
						</h2>
						<span
							v-if="visibleInstances.length > 0"
							class="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11px] font-bold bg-surface-3 border border-solid border-surface-5 text-secondary tabular-nums"
						>
							{{ visibleInstances.length }}
							{{ visibleInstances.length === 1 ? 'Instance' : 'Instances' }}
						</span>
						<span
							v-if="runningCount > 0"
							class="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[11px] font-bold bg-emerald-500/15 border border-solid border-emerald-500/30 text-emerald-500"
						>
							<span class="size-1.5 rounded-full bg-emerald-500 animate-pulse" />
							{{ runningCount }} Running
						</span>
					</div>

					<div class="flex items-center gap-3 shrink-0">
						<button
							type="button"
							class="inline-flex items-center gap-1.5 text-sm font-semibold text-secondary hover:text-brand bg-transparent border-0 cursor-pointer p-0 transition-colors"
							@click="router.push('/library')"
						>
							<LibraryIcon class="size-4" />
							<span>Open Library</span>
						</button>
						<button
							type="button"
							class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-xl border border-solid border-brand/35 bg-brand/12 hover:bg-brand/20 text-xs font-bold text-brand cursor-pointer transition-colors"
							@click="showCreationModal?.()"
						>
							<PlusIcon class="size-3.5" />
							<span>New Instance</span>
						</button>
					</div>
				</div>

				<!-- Recent Instances Quick-Play Grid -->
				<div
					v-if="recentInstances.length > 0"
					class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4"
				>
					<article
						v-for="inst in recentInstances"
						:key="inst.id"
						class="solara-quickplay-card group rounded-2xl border border-solid bg-surface-2 hover:bg-surface-3 p-4 flex flex-col justify-between gap-4 cursor-pointer shadow-sm"
						:class="
							isInstanceRunning(inst.id)
								? 'border-emerald-500/45'
								: 'border-surface-5 hover:border-brand/55'
						"
						@click="openInstancePage(inst.id)"
					>
						<div class="flex items-start gap-3 min-w-0">
							<div class="relative shrink-0">
								<Avatar
									:src="getInstanceIconUrl(inst.icon_path)"
									:alt="inst.name"
									size="46px"
									:tint-by="inst.id"
									pad-transparent-corners
									class="rounded-xl border border-solid border-surface-5"
								/>
								<span
									v-if="isInstanceRunning(inst.id)"
									class="absolute -bottom-1 -right-1 size-3 rounded-full bg-emerald-500 border-2 border-surface-2 animate-pulse"
								/>
							</div>

							<div class="flex flex-col gap-1 min-w-0 flex-1">
								<h3
									class="m-0 text-sm font-extrabold text-contrast group-hover:text-brand transition-colors truncate"
								>
									{{ inst.name }}
								</h3>
								<div class="flex flex-wrap items-center gap-1.5">
									<span
										class="inline-flex items-center px-2 py-0.5 rounded-md text-[10.5px] font-bold border border-solid"
										:class="getLoaderBadgeClass(inst.loader)"
									>
										{{ formatLoaderName(inst.loader) }}
									</span>
									<span class="text-[11px] font-semibold text-secondary">
										{{ inst.game_version }}
									</span>
								</div>
							</div>
						</div>

						<div class="flex items-center justify-between gap-2 text-[11px] text-secondary">
							<span class="inline-flex items-center gap-1 truncate">
								<ClockIcon class="size-3.5 shrink-0 opacity-75" />
								<span class="truncate">{{ formatLastPlayed(inst) }}</span>
							</span>
							<span v-if="formatPlaytime(inst)" class="font-semibold tabular-nums shrink-0">
								{{ formatPlaytime(inst) }}
							</span>
						</div>

						<div class="flex items-center gap-2 pt-2.5 border-0 border-t border-solid border-surface-5/65">
							<button
								type="button"
								:disabled="
									isInstanceLaunching(inst.id) ||
									(!isInstanceRunning(inst.id) &&
										(inst.launch_blocked || inst.install_stage !== 'installed'))
								"
								class="flex-1 inline-flex items-center justify-center gap-1.5 px-3 py-2 rounded-xl border-0 text-xs font-extrabold cursor-pointer transition-all disabled:opacity-60 disabled:cursor-not-allowed"
								:class="
									isInstanceRunning(inst.id)
										? 'bg-red/15 text-red hover:bg-red hover:text-[var(--color-accent-contrast)]'
										: 'bg-brand text-[var(--color-accent-contrast)] hover:brightness-110'
								"
								@click.stop="handleToggleInstance(inst)"
							>
								<SpinnerIcon
									v-if="isInstanceLaunching(inst.id) || inst.install_stage === 'minecraft_installing' || inst.install_stage === 'pack_installing'"
									class="size-3.5 animate-spin"
								/>
								<StopCircleIcon v-else-if="isInstanceRunning(inst.id)" class="size-3.5" />
								<PlayIcon v-else class="size-3.5" />
								<span>
									{{
										isInstanceRunning(inst.id)
											? 'Stop'
											: isInstanceLaunching(inst.id)
												? 'Launching...'
												: inst.install_stage === 'installed'
													? 'Play'
													: 'Installing...'
									}}
								</span>
							</button>
							<button
								type="button"
								class="px-2.5 py-2 rounded-xl border border-solid border-surface-5 bg-surface-3 hover:bg-surface-4 text-xs font-semibold text-secondary hover:text-contrast cursor-pointer transition-colors"
								@click.stop="openInstancePage(inst.id)"
							>
								Open
							</button>
						</div>
					</article>
				</div>

				<!-- Inviting Empty State when no instances exist yet -->
				<div
					v-else
					class="solara-empty-launchpad rounded-2xl border border-solid border-surface-5 bg-surface-2/80 p-6 md:p-7 flex flex-col sm:flex-row items-start sm:items-center justify-between gap-5"
				>
					<div class="flex items-center gap-4 min-w-0">
						<div
							class="size-12 rounded-2xl bg-brand/12 border border-solid border-brand/25 text-brand flex items-center justify-center shrink-0"
						>
							<PlayIcon class="size-5" />
						</div>
						<div class="flex flex-col gap-1 min-w-0">
							<h3 class="m-0 text-base font-extrabold text-contrast">
								Ready to start your first Minecraft profile?
							</h3>
							<p class="m-0 text-xs text-secondary leading-relaxed">
								Create a custom Fabric, Forge, NeoForge, or Vanilla instance, or install a
								community modpack in one click.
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

				<!-- Quick Launchpad Shortcuts Strip (Above News & Updates) -->
				<div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3.5 pt-2">
					<button
						v-for="pad in quickLaunchpadItems"
						:key="pad.id"
						type="button"
						class="solara-launchpad-tile group flex items-center gap-3.5 rounded-2xl border border-solid border-surface-5 bg-surface-2 hover:bg-surface-3 hover:border-brand/45 p-3.5 text-left cursor-pointer"
						@click="pad.action()"
					>
						<div
							class="solara-launchpad-icon size-10 rounded-xl flex items-center justify-center shrink-0 transition-transform duration-200 group-hover:scale-105"
							:class="pad.accentClass"
						>
							<component :is="pad.icon" class="size-5" />
						</div>
						<div class="flex flex-col gap-0.5 min-w-0">
							<span class="text-sm font-bold text-contrast group-hover:text-brand transition-colors truncate">
								{{ pad.title }}
							</span>
							<span class="text-[11.5px] text-secondary line-clamp-2 leading-snug">
								{{ pad.description }}
							</span>
						</div>
					</button>
				</div>
			</section>

			<!-- Section A: All News from Solara (5 vertical cards + See all news -> last 30 only) -->
			<section class="flex flex-col gap-4">
				<div class="flex items-center justify-between gap-4">
					<h2 class="text-xl md:text-2xl font-extrabold text-contrast tracking-tight m-0">
						All News from Solara
					</h2>
					<button
						type="button"
						class="text-sm font-semibold text-brand hover:underline bg-transparent border-0 cursor-pointer p-0 shrink-0"
						@click="openAllNews"
					>
						See all news
					</button>
				</div>

				<div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 gap-4">
					<article
						v-for="item in featuredNewsItems"
						:key="item.id"
						class="solara-news-card group rounded-2xl border border-solid border-surface-5 bg-surface-2 hover:border-brand/55 hover:bg-surface-3 transition-all p-4 flex flex-col justify-between min-h-[14.5rem] cursor-pointer shadow-sm"
						@click="openNewsDetail(item)"
					>
						<div class="flex flex-col gap-2.5">
							<div class="flex items-center justify-between gap-2">
								<span
									class="inline-flex px-2 py-0.5 rounded-md text-[11px] font-bold bg-brand/10 text-brand border border-solid border-brand/20"
								>
									{{ item.publicVersion }}
								</span>
								<span class="text-[11px] text-secondary truncate">
									{{ formatDate(item.date) }}
								</span>
							</div>

							<h3
								class="text-sm font-bold text-contrast group-hover:text-brand transition-colors m-0 line-clamp-2 leading-snug"
							>
								{{ item.title }}
							</h3>

							<p class="text-xs text-secondary m-0 line-clamp-4 leading-relaxed">
								{{ item.summary }}
							</p>
						</div>

						<div class="pt-3 mt-2 border-0 border-t border-solid border-surface-5/60 flex items-center justify-end">
							<button
								type="button"
								class="inline-flex items-center gap-1 text-xs font-bold text-brand group-hover:underline bg-transparent border-0 p-0 cursor-pointer"
								@click.stop="openNewsDetail(item)"
							>
								<span>... Read more</span>
							</button>
						</div>
					</article>
				</div>
			</section>

			<!-- Section B: All updates of solara launcher (Horizontal boxed row + All version history -> last 30 only) -->
			<section class="flex flex-col gap-4">
				<div class="flex items-center justify-between gap-4">
					<h2 class="text-xl md:text-2xl font-extrabold text-contrast tracking-tight m-0">
						All updates of solara launcher
					</h2>
					<div class="flex items-center gap-3 shrink-0">
						<div class="hidden sm:flex items-center gap-1">
							<button
								type="button"
								aria-label="Scroll updates left"
								class="size-7 rounded-lg border border-solid border-surface-5 bg-surface-2 hover:bg-surface-3 text-secondary hover:text-contrast flex items-center justify-center cursor-pointer transition-colors"
								@click="scrollUpdatesStrip(-1)"
							>
								<ChevronLeftIcon class="size-4" />
							</button>
							<button
								type="button"
								aria-label="Scroll updates right"
								class="size-7 rounded-lg border border-solid border-surface-5 bg-surface-2 hover:bg-surface-3 text-secondary hover:text-contrast flex items-center justify-center cursor-pointer transition-colors"
								@click="scrollUpdatesStrip(1)"
							>
								<ChevronRightIcon class="size-4" />
							</button>
						</div>
						<button
							type="button"
							class="text-sm font-semibold text-brand hover:underline bg-transparent border-0 cursor-pointer p-0"
							@click="openAllVersions"
						>
							All version history
						</button>
					</div>
				</div>

				<!-- Framed Horizontal Row matching sketch -->
				<div
					class="rounded-2xl border border-solid border-surface-5 bg-surface-2/60 p-4 shadow-sm"
				>
					<div
						ref="updatesStripRef"
						class="solara-updates-strip flex gap-3.5 overflow-x-auto pb-1 snap-x snap-mandatory"
					>
						<article
							v-for="release in allVersionUpdates"
							:key="release.version"
							class="group snap-start shrink-0 w-[16.5rem] sm:w-[17.5rem] rounded-xl border border-solid border-surface-5 bg-surface-2 hover:border-brand/55 hover:bg-surface-3 transition-all p-4 flex flex-col justify-between min-h-[12rem] cursor-pointer"
							@click="openUpdateDetail(release)"
						>
							<div class="flex flex-col gap-2">
								<div class="flex items-center justify-between gap-2">
									<span
										class="px-2.5 py-0.5 rounded-md text-xs font-black"
										:class="
											release.isLatest
												? 'bg-brand text-[var(--color-accent-contrast)]'
												: 'bg-surface-4 text-contrast'
										"
									>
										{{ release.version }}
									</span>
									<span class="text-[11px] text-secondary truncate">
										{{ release.date }}
									</span>
								</div>

								<h3
									class="text-sm font-bold text-contrast group-hover:text-brand transition-colors m-0 line-clamp-2 leading-snug"
								>
									{{ release.title }}
								</h3>

								<p class="text-xs text-secondary m-0 line-clamp-3 leading-relaxed">
									{{ release.featuresAdded[0] || release.issuesFixed[0] }}
								</p>
							</div>

							<div class="pt-2.5 mt-2 flex items-center justify-between text-xs">
								<span class="text-[11px] text-secondary">{{ release.channel }}</span>
								<button
									type="button"
									class="font-bold text-brand group-hover:underline bg-transparent border-0 p-0 cursor-pointer"
									@click.stop="openUpdateDetail(release)"
								>
									... Read more
								</button>
							</div>
						</article>
					</div>
				</div>
			</section>
		</div>

		<!-- ============================================================
		     MODALS: News Detail, See All News (Last 30), Update Detail, All Version History (Last 30)
		     ============================================================ -->

		<!-- News Detail Modal -->
		<NewModal ref="newsDetailModal" :header="activeNewsItem?.title || 'Solara News'" max-width="640px">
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
					<ul v-if="activeNewsItem.bullets.length > 0" class="m-0 pl-5 space-y-2 text-sm text-primary">
						<li v-for="(bullet, idx) in activeNewsItem.bullets" :key="idx">{{ bullet }}</li>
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
							<p class="text-xs text-secondary m-0 line-clamp-2">{{ item.summary }}</p>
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
			:header="activeVersionEntry ? `Solara Launcher ${activeVersionEntry.version}` : 'Update Changelog'"
			max-width="680px"
		>
			<div v-if="activeVersionEntry" class="flex flex-col gap-4 w-full max-w-[40rem]">
				<div class="flex flex-wrap items-center gap-2">
					<span class="px-2.5 py-0.5 rounded-md text-xs font-black bg-brand text-[var(--color-accent-contrast)]">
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
							<li v-for="(feat, i) in activeVersionEntry.featuresAdded" :key="i">{{ feat }}</li>
						</ul>
					</div>

					<div class="rounded-xl border border-solid border-surface-5 bg-surface-3 p-3.5">
						<h4 class="text-xs font-bold uppercase tracking-wider text-contrast m-0 mb-2">
							Issues Fixed
						</h4>
						<ul class="m-0 pl-4 space-y-1.5 text-xs text-primary list-disc">
							<li v-for="(fix, i) in activeVersionEntry.issuesFixed" :key="i">{{ fix }}</li>
						</ul>
					</div>

					<div class="rounded-xl border border-solid border-surface-5 bg-surface-3 p-3.5">
						<h4 class="text-xs font-bold uppercase tracking-wider text-contrast m-0 mb-2">
							Future Updates Implementation
						</h4>
						<ul class="m-0 pl-4 space-y-1.5 text-xs text-primary list-disc">
							<li v-for="(fut, i) in activeVersionEntry.futureUpdates" :key="i">{{ fut }}</li>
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
				<p class="text-xs text-secondary m-0">
					Showing the latest {{ allVersionUpdates.length }} releases (last 30 only).
				</p>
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

<style scoped lang="scss">
.solara-hero-ambient {
	background:
		radial-gradient(
			46% 48% at 50% 38%,
			color-mix(in srgb, var(--color-brand) 12%, transparent) 0%,
			rgba(255, 181, 90, 0.04) 44%,
			transparent 74%
		),
		radial-gradient(
			28% 48% at 90% 50%,
			color-mix(in srgb, var(--color-brand) 12%, transparent) 0%,
			transparent 70%
		);
}

.solara-eyebrow {
	border: 1px solid color-mix(in srgb, var(--color-brand) 32%, transparent);
	box-shadow: 0 4px 20px -8px color-mix(in srgb, var(--color-brand) 45%, transparent);
}

.solara-welcome-lead {
	letter-spacing: -0.025em;
}

.solara-welcome-divider {
	background: linear-gradient(90deg, transparent 0%, #3dd6f5 32%, #ffb55a 68%, transparent 100%);
	opacity: 0.9;
}

.solara-greeting-text {
	color: color-mix(in srgb, var(--color-contrast) 72%, var(--color-secondary));
}

.solara-logo-aura {
	background: radial-gradient(
		circle at center,
		rgba(61, 214, 245, 0.28) 0%,
		rgba(255, 181, 90, 0.14) 48%,
		transparent 74%
	);
	filter: blur(20px);
	animation: solara-aura-pulse 4.4s ease-in-out infinite;
}

.solara-logo-float {
	animation: solara-logo-bob 4s ease-in-out infinite;
	filter: drop-shadow(0 12px 26px rgba(61, 214, 245, 0.28))
		drop-shadow(0 4px 12px rgba(255, 181, 90, 0.16));
}

@keyframes solara-logo-bob {
	0%,
	100% {
		transform: translateY(0px) scale(1);
	}
	50% {
		transform: translateY(-6px) scale(1.03);
	}
}

@keyframes solara-aura-pulse {
	0%,
	100% {
		opacity: 0.72;
		transform: scale(0.94);
	}
	50% {
		opacity: 1;
		transform: scale(1.08);
	}
}

@media (prefers-reduced-motion: reduce) {
	.solara-logo-aura,
	.solara-logo-float {
		animation: none;
	}
}

.solara-username-text {
	color: var(--color-brand);
	background: linear-gradient(
		120deg,
		#7be8ff 0%,
		#3dd6f5 42%,
		#67e8f9 68%,
		#ffb55a 100%
	);
	-webkit-background-clip: text;
	background-clip: text;
	-webkit-text-fill-color: transparent;
	filter: drop-shadow(0 6px 24px rgba(61, 214, 245, 0.22));
}

:global(.light-mode) .solara-username-text {
	background: linear-gradient(
		120deg,
		#0e7490 0%,
		#0891b2 44%,
		#0284c7 72%,
		#d97706 100%
	);
	-webkit-background-clip: text;
	background-clip: text;
	-webkit-text-fill-color: transparent;
	filter: drop-shadow(0 4px 14px rgba(14, 116, 144, 0.16));
}

.solara-skin-glow {
	background: radial-gradient(
		circle at center,
		color-mix(in srgb, var(--color-brand) 22%, transparent) 0%,
		transparent 68%
	);
	filter: blur(26px);
}

.solara-signin-pill,
.solara-account-pill {
	border: 2px solid color-mix(in srgb, var(--color-brand) 65%, transparent);
	box-shadow: 0 8px 28px -12px color-mix(in srgb, var(--color-brand) 42%, transparent);
	transition:
		border-color 0.2s ease,
		background-color 0.2s ease,
		box-shadow 0.2s ease,
		transform 0.15s ease;
}

.solara-signin-pill:hover,
.solara-account-pill:hover {
	border-color: var(--color-brand);
	transform: translateY(-1px);
	box-shadow: 0 12px 32px -10px color-mix(in srgb, var(--color-brand) 58%, transparent);
}

.solara-quickplay-card,
.solara-launchpad-tile,
.solara-news-card {
	transition:
		transform 0.18s ease,
		border-color 0.18s ease,
		background-color 0.18s ease,
		box-shadow 0.18s ease;
}

.solara-quickplay-card:hover,
.solara-launchpad-tile:hover,
.solara-news-card:hover {
	transform: translateY(-2px);
	box-shadow: 0 12px 26px -14px color-mix(in srgb, var(--color-brand) 38%, transparent);
}

.solara-empty-launchpad {
	background: linear-gradient(
		135deg,
		color-mix(in srgb, var(--color-brand) 7%, var(--surface-2)) 0%,
		var(--surface-2) 60%
	);
}

.solara-pad-cyan {
	background: color-mix(in srgb, var(--color-brand) 14%, transparent);
	color: var(--color-brand);
}

.solara-pad-emerald {
	background: rgba(16, 185, 129, 0.14);
	color: #10b981;
}

:global(.light-mode) .solara-pad-emerald {
	color: #059669;
}

.solara-pad-amber {
	background: rgba(245, 158, 11, 0.14);
	color: #f59e0b;
}

:global(.light-mode) .solara-pad-amber {
	color: #d97706;
}

.solara-pad-blue {
	background: rgba(59, 130, 246, 0.14);
	color: #3b82f6;
}

:global(.light-mode) .solara-pad-blue {
	color: #2563eb;
}

.solara-updates-strip {
	scrollbar-width: thin;
	scrollbar-color: var(--color-button-bg) transparent;
}
</style>
