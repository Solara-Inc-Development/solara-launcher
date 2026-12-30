<script setup lang="ts">
import DeskArt from '@/components/ui/DeskArt.vue'
import {
	BoxesIcon,
	LibraryIcon,
	ListIcon,
	ImageIcon,
	GridIcon,
	FolderOpenIcon,
	HomeIcon,
	PlayIcon,
	StarIcon,
	PackageIcon,
	PlusIcon,
	SearchIcon,
	SpinnerIcon,
	TrashIcon,
	XIcon,
} from '@modrinth/assets'
import { Combobox } from '@modrinth/ui'
import { Button, IconButton, injectNotificationManager } from '@/solara-ui'
import { useQuery } from '@tanstack/vue-query'
import dayjs from 'dayjs'
import { computed, inject, ref, watchEffect } from 'vue'
import { useRouter } from 'vue-router'

import FavoriteButton from '@/features/library/FavoriteButton.vue'
import { isFavorite, playSeconds } from '@/features/library/use-favorites'
import { readPreference, savePreference } from '@/features/home/preferences'
import CoverPrint from '@/features/home/CoverPrint.vue'
import {
	saveFeatured,
	covers,
	coverChoice,
	chooseCover,
	syncInstanceCovers,
} from '@/features/home/scenes'
import { showInstanceInFolder } from '@/helpers/utils.js'
import Instance from '@/components/ui/Instance.vue'
import { useHiddenInstances } from '@/features/library/hidden-instances/use-hidden-instances'
import {
	deleteSolaraRustInstance,
	ensureSolaraRustLoaded,
	openSolaraRustFolder,
	playOrInstallSolaraRustInstance,
	showSolaraRust,
	solaraRustActiveId,
	solaraRustBusy,
	solaraRustError,
	solaraRustInstances,
	solaraRustProgressPct,
	solaraRustProgressText,
	solaraRustRowLabel,
	solaraRustStatus,
} from '@/features/instances/use-solara-rust'
import { instanceListQueryOptions } from '@/pages/instance/query-options'
import { useRootBreadcrumb } from '@/shared/breadcrumbs'

defineOptions({
	name: 'LibraryPage',
})

ensureSolaraRustLoaded()

useRootBreadcrumb({
	slot: 'root',
	id: 'library',
	label: 'Library',
	to: '/library',
	visual: { type: 'icon', component: LibraryIcon },
})

const coverId = ref('')
const picker = ref<HTMLDialogElement>()
function changeCover(id: string) {
	coverId.value = id
	picker.value?.showModal()
}
function applyCover(label: string) {
	chooseCover(coverId.value, label)
	picker.value?.close()
}
const router = useRouter()
const { handleError } = injectNotificationManager()
const viewMode = ref(readPreference('solara.library.view') === 'list' ? 'list' : 'grid')
function setView(mode: 'grid' | 'list') {
	viewMode.value = mode
	savePreference('solara.library.view', mode)
}
function featureOnHome(id: string) {
	saveFeatured(id)
	void router.push('/')
}
function duration(seconds: number) {
	const hours = Math.floor(seconds / 3600)
	const minutes = Math.floor(seconds / 60) % 60
	return hours ? `${hours}h ${minutes}m` : seconds && !minutes ? '< 1m' : `${minutes}m`
}
const showCreationModal = inject<(() => void) | undefined>('showCreationModal', undefined)

const instancesQuery = useQuery(instanceListQueryOptions())
const { hiddenIds } = useHiddenInstances()

const favoritesOnly = ref(false)
const searchQuery = ref('')
const selectedLoader = ref<string>('all')
const sortBy = ref<'recent' | 'name' | 'created' | 'played'>('recent')
const SORT_OPTIONS: {
	value: 'recent' | 'name' | 'created' | 'played'
	label: string
}[] = [
	{ value: 'recent', label: 'Recently played' },
	{ value: 'played', label: 'Most played' },
	{ value: 'name', label: 'Name (A–Z)' },
	{ value: 'created', label: 'Date created' },
]

const visibleInstances = computed(() =>
	(instancesQuery.data.value ?? []).filter((instance) => !hiddenIds.value.has(instance.id)),
)

watchEffect(() => {
	syncInstanceCovers(visibleInstances.value.map((instance) => instance.id))
})

const totalPlayed = computed(() =>
	duration(visibleInstances.value.reduce((sum, item) => sum + playSeconds(item), 0)),
)

const availableLoaders = computed(() => {
	const set = new Set<string>()
	for (const inst of visibleInstances.value) {
		if (inst.loader) set.add(inst.loader.toLowerCase())
	}
	return ['all', ...Array.from(set).sort()]
})

const filteredInstances = computed(() => {
	const q = searchQuery.value.trim().toLowerCase()
	const loader = selectedLoader.value

	const list = visibleInstances.value.filter((inst) => {
		if (favoritesOnly.value && !isFavorite(inst)) return false
		if (loader !== 'all' && inst.loader.toLowerCase() !== loader) {
			return false
		}
		if (!q) return true
		return (
			inst.name.toLowerCase().includes(q) ||
			inst.game_version.toLowerCase().includes(q) ||
			inst.loader.toLowerCase().includes(q)
		)
	})

	return list.sort((a, b) => {
		if (sortBy.value === 'played')
			return playSeconds(b) - playSeconds(a) || a.name.localeCompare(b.name)
		if (sortBy.value === 'name') {
			return a.name.localeCompare(b.name)
		}
		if (sortBy.value === 'created') {
			return dayjs(b.created).valueOf() - dayjs(a.created).valueOf()
		}
		const aTime = Math.max(
			dayjs(a.created).valueOf(),
			a.last_played ? dayjs(a.last_played).valueOf() : 0,
		)
		const bTime = Math.max(
			dayjs(b.created).valueOf(),
			b.last_played ? dayjs(b.last_played).valueOf() : 0,
		)
		if (aTime === bTime) return a.name.localeCompare(b.name)
		return bTime - aTime
	})
})

function formatLoaderLabel(loader: string): string {
	if (loader === 'all') return 'All'
	if (loader === 'neoforge') return 'NeoForge'
	return loader.charAt(0).toUpperCase() + loader.slice(1)
}

function clearFilters() {
	favoritesOnly.value = false
	searchQuery.value = ''
	selectedLoader.value = 'all'
}

function openCreateInstance() {
	showCreationModal?.()
}

function openBrowseModpacks() {
	void router.push('/browse/modpack')
}
</script>

<template>
	<div class="solara-library-page w-full max-w-6xl mx-auto px-6 md:px-10 py-7 flex flex-col gap-6">
		<!-- Header -->
		<header v-landscape-motion class="landmark library-land flex flex-wrap items-center justify-between gap-4">
			<div>
				<div class="section-label">Java Edition</div>
				<h1 class="view-title">Library</h1>
				<p v-if="visibleInstances.length" class="library-stats">
					{{ visibleInstances.length }}
					{{ visibleInstances.length === 1 ? 'instance' : 'instances' }}
					<span>·</span> {{ totalPlayed }} played
				</p>
			</div>
			<DeskArt kind="books" />

			<div class="flex flex-wrap items-center gap-2.5">
				<Button type="outlined" @click="openBrowseModpacks">
					<PackageIcon class="size-4" />
					<span>Browse Modpacks</span>
				</Button>
				<Button color="brand" @click="openCreateInstance">
					<PlusIcon class="size-4" />
					<span>New Instance</span>
				</Button>
			</div>
		</header>

		<!-- Pure-OLED Open Search & Filter Strip -->
		<section
			v-if="visibleInstances.length > 0"
			class="filter-strip flex flex-wrap items-center justify-between gap-3"
		>
			<div class="relative flex-1 min-w-[14rem] max-w-md">
				<SearchIcon
					class="pointer-events-none absolute left-3.5 top-1/2 -translate-y-1/2 size-4 text-secondary"
				/>
				<input
					v-model="searchQuery"
					type="text"
					placeholder="Search by name, version or loader"
					aria-label="Search instances"
					class="solara-oled-input w-full rounded-xl bg-bg-raised py-2.5 pl-10 pr-8 text-sm text-contrast placeholder:text-secondary focus:outline-none transition-all"
				/>
				<button
					v-if="searchQuery"
					type="button"
					aria-label="Clear search"
					class="absolute right-2.5 top-1/2 -translate-y-1/2 p-0.5 rounded bg-transparent border-0 text-secondary hover:text-contrast cursor-pointer flex"
					@click="searchQuery = ''"
				>
					<XIcon class="size-3.5" />
				</button>
			</div>

			<div class="flex flex-wrap items-center gap-2">
				<div class="loader-filters flex flex-wrap items-center gap-1.5">
					<button
						v-for="loader in availableLoaders"
						:key="loader"
						:aria-pressed="selectedLoader === loader"
						type="button"
						class="px-3 py-1.5 rounded-xl text-xs font-semibold border-0 cursor-pointer transition-all duration-150"
						:class="
							selectedLoader === loader
								? 'bg-brand text-[var(--color-accent-contrast)] shadow-sm'
								: 'bg-bg-raised text-secondary hover:bg-surface-4 hover:text-contrast'
						"
						@click="selectedLoader = loader"
					>
						{{ formatLoaderLabel(loader) }}
					</button>
				</div>

				<button
					class="favorites-filter"
					type="button"
					:aria-pressed="favoritesOnly"
					@click="favoritesOnly = !favoritesOnly"
				>
					<StarIcon class="size-4" /> Favorites
				</button>
				<div class="w-40 shrink-0">
					<Combobox v-model="sortBy" :options="SORT_OPTIONS" placeholder="Sort" trigger-size="sm" />
				</div>
				<div class="view-toggle">
					<button
						aria-label="Grid view"
						title="Grid view"
						:aria-pressed="viewMode === 'grid'"
						@click="setView('grid')"
					>
						<GridIcon />
					</button>
					<button
						aria-label="List view"
						title="List view"
						:aria-pressed="viewMode === 'list'"
						@click="setView('list')"
					>
						<ListIcon />
					</button>
				</div>
			</div>
		</section>

		<!-- Solara-Rust native instances -->
		<section
			v-if="showSolaraRust && solaraRustInstances.length"
			class="mb-4 flex flex-col gap-2.5"
			aria-label="Solara-Rust Instances"
		>
			<div class="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-secondary">
				<BoxesIcon class="size-3.5 text-brand" aria-hidden="true" />
				<span>Solara-Rust</span>
			</div>
			<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
				<div
					v-for="inst in solaraRustInstances"
					:key="`solara-rust-${inst.id}`"
					class="solara-library-card flex flex-col gap-3 rounded-2xl border border-solid border-surface-4 bg-surface-2 p-4"
				>
					<div class="flex items-center justify-between gap-3">
						<button
							type="button"
							class="flex min-w-0 flex-1 cursor-pointer items-center gap-3 border-0 bg-transparent p-0 text-left"
							:aria-label="`Manage ${inst.name}`"
							@click="router.push(`/solara-rust/${encodeURIComponent(inst.id)}`)"
						>
							<div
								class="flex size-10 shrink-0 items-center justify-center rounded-xl border border-solid border-surface-5 bg-surface-3 text-brand"
							>
								<BoxesIcon class="size-5" aria-hidden="true" />
							</div>
							<div class="min-w-0">
								<strong class="block truncate text-sm text-contrast">{{ inst.name }}</strong>
								<span class="block truncate text-xs text-secondary">
									Solara-Rust · {{ inst.game_version }}
									<template v-if="inst.installed_build"> · {{ inst.installed_build }}</template>
								</span>
							</div>
						</button>
						<div class="flex shrink-0 items-center gap-1.5">
							<Button
								type="colored"
								color="brand"
								size="sm"
								:disabled="
									solaraRustBusy ||
									solaraRustStatus === 'unknown' ||
									solaraRustStatus === 'checking'
								"
								@click="playOrInstallSolaraRustInstance(inst.id)"
							>
								<SpinnerIcon
									v-if="solaraRustActiveId === inst.id && solaraRustBusy"
									class="size-3.5 animate-spin"
									aria-hidden="true"
								/>
								<PlayIcon v-else class="size-3.5" aria-hidden="true" />
								{{ solaraRustRowLabel(inst.id) }}
							</Button>
							<IconButton
								type="quiet"
								size="sm"
								:circular="false"
								label="Open folder"
								@click="openSolaraRustFolder(inst.id)"
							>
								<FolderOpenIcon class="size-3.5" aria-hidden="true" />
							</IconButton>
							<IconButton
								type="quiet"
								size="sm"
								:circular="false"
								:disabled="solaraRustActiveId === inst.id && solaraRustBusy"
								label="Delete instance"
								@click="deleteSolaraRustInstance(inst.id)"
							>
								<TrashIcon class="size-3.5" aria-hidden="true" />
							</IconButton>
						</div>
					</div>
					<div
						v-if="solaraRustActiveId === inst.id && solaraRustProgressText"
						class="flex flex-col gap-1"
						role="status"
					>
						<div class="flex items-center justify-between gap-2 text-xs text-contrast">
							<span class="truncate">{{ solaraRustProgressText }}</span>
							<span v-if="solaraRustProgressPct !== null" class="shrink-0 font-semibold text-brand">
								{{ solaraRustProgressPct }}%
							</span>
						</div>
						<div class="h-2 overflow-hidden rounded-full bg-surface-4">
							<div
								class="h-full rounded-full bg-brand transition-[width] duration-200"
								:style="{ width: `${solaraRustProgressPct ?? 100}%` }"
							/>
						</div>
					</div>
				</div>
			</div>
			<p v-if="solaraRustError" class="m-0 text-sm text-red" role="alert">{{ solaraRustError }}</p>
		</section>

		<!-- Loading state -->
		<div
			v-if="instancesQuery.isPending.value && visibleInstances.length === 0"
			class="flex flex-col items-center justify-center gap-3 py-20 text-secondary"
		>
			<SpinnerIcon class="size-7 animate-spin text-brand" />
			<span class="text-sm font-medium">Loading your instances...</span>
		</div>

		<!-- Empty library state -->
		<div
			v-else-if="instancesQuery.isError.value && visibleInstances.length === 0"
			class="flex items-center gap-3"
			role="alert"
		>
			Couldn’t load your instances.
			<Button @click="instancesQuery.refetch()">Retry</Button>
		</div>
		<div
			v-else-if="visibleInstances.length === 0 && !(showSolaraRust && solaraRustInstances.length)"
			class="rounded-3xl bg-bg-raised px-6 py-16 flex flex-col items-center justify-center text-center gap-4"
		>
			<div class="size-16 rounded-2xl bg-brand/12 text-brand flex items-center justify-center">
				<LibraryIcon class="size-8" />
			</div>
			<div class="flex flex-col gap-1.5 max-w-md">
				<h2 class="text-xl font-extrabold text-contrast m-0">No instances yet</h2>
				<p class="text-sm text-secondary m-0 leading-relaxed">
					Create an instance or browse modpacks to get started.
				</p>
			</div>
			<div class="flex flex-wrap items-center justify-center gap-3 mt-1">
				<Button color="brand" @click="openCreateInstance">
					<PlusIcon class="size-4" />
					<span>Create Instance</span>
				</Button>
				<Button type="outlined" @click="openBrowseModpacks">
					<PackageIcon class="size-4" />
					<span>Browse Modpacks</span>
				</Button>
			</div>
		</div>

		<!-- No search matches -->
		<div
			v-else-if="filteredInstances.length === 0"
			class="rounded-2xl bg-bg-raised px-6 py-12 flex flex-col items-center justify-center text-center gap-3"
		>
			<p class="text-base font-bold text-contrast m-0">No matching instances</p>
			<p class="text-sm text-secondary m-0">
				Try a different search query or reset your loader filter.
			</p>
			<Button type="outlined" size="small" @click="clearFilters">Clear filters</Button>
		</div>

		<!-- Smooth Pure-OLED Instances Grid -->
		<section v-else class="library-grid" :class="{ rows: viewMode === 'list' }">
			<div
				v-for="(instance, idx) in filteredInstances"
				:key="instance.id"
				:style="{ animationDelay: `${Math.min(idx, 12) * 24}ms` }"
				class="solara-library-card solara-card-animate rounded-2xl overflow-hidden"
			>
				<button
					type="button"
					class="library-art"
					:aria-label="'Manage ' + instance.name"
					@click="router.push('/instance/' + encodeURIComponent(instance.id))"
				>
					<CoverPrint :id="instance.id" />
				</button>
				<Instance :instance="instance" library-card />
				<div class="card-actions">
					<small>{{
						playSeconds(instance) ? duration(playSeconds(instance)) + ' played' : 'New instance'
					}}</small>
					<button
						title="Change cover"
						:aria-label="'Change cover for ' + instance.name"
						@click="changeCover(instance.id)"
					>
						<ImageIcon />
					</button>
					<button
						title="Show on Home"
						:aria-label="'Show ' + instance.name + ' on Home'"
						@click="featureOnHome(instance.id)"
					>
						<HomeIcon />
					</button>
					<button
						title="Open folder"
						:aria-label="'Open folder for ' + instance.name"
						@click="showInstanceInFolder(instance.id).catch(handleError)"
					>
						<FolderOpenIcon />
					</button>
					<FavoriteButton class="favorite" :instance="instance" />
				</div>
			</div>
		</section>
		<dialog
			ref="picker"
			class="cover-picker"
			aria-labelledby="cover-title"
			@click.self="picker?.close()"
		>
			<div class="p-5">
				<header class="flex items-center justify-between mb-4">
					<h2 id="cover-title" class="text-lg m-0">Choose a cover</h2>
					<button aria-label="Close covers" @click="picker?.close()">
						<XIcon class="size-4" />
					</button>
				</header>
				<div class="covers">
					<button
						v-for="cover in covers"
						:key="cover.label"
						:aria-pressed="coverChoice(coverId) === cover.label"
						@click="applyCover(cover.label)"
					>
						<img :src="cover.src" alt="" />
						{{ cover.label }}
					</button>
				</div>
				<button class="mt-4" @click="applyCover('')">Reset to default</button>
			</div>
		</dialog>
	</div>
</template>

<style scoped>
.cover-picker {
	border: 1px solid var(--surface-5);
	background: var(--solara-panel);
	border-radius: 1.2rem;
	color: var(--color-contrast);
	padding: 0;
	margin: auto;
	width: min(44rem, 92vw);
}
.cover-picker::backdrop {
	background: #03050bb0;
}
.cover-picker button {
	background: var(--surface-4);
	border: 1px solid transparent;
	border-radius: 0.7rem;
	font-size: 0.8rem;
	font-weight: 650;
	padding: 0.55rem 0.8rem;
	color: inherit;
	cursor: pointer;
}
.cover-picker button:hover,
.cover-picker button[aria-pressed='true'] {
	border-color: var(--color-brand);
}
.covers {
	display: grid;
	grid-template-columns: repeat(4, minmax(0, 1fr));
	gap: 0.65rem;
}
@media (max-width: 620px) {
	.covers {
		grid-template-columns: repeat(2, minmax(0, 1fr));
	}
}
.covers button {
	padding: 0 0 0.65rem;
	overflow: hidden;
}
.covers img {
	display: block;
	width: 100%;
	margin-bottom: 0.6rem;
	image-rendering: pixelated;
}

.solara-library-card {
	position: relative;
}
.library-stats {
	margin: 0.5rem 0 0;
	font-size: 0.82rem;
	color: var(--color-secondary);
}
.library-stats span {
	margin: 0 0.25rem;
}
.view-toggle,
.card-actions {
	display: flex;
	gap: 0.25rem;
	align-items: center;
}
.view-toggle {
	padding: 0.15rem;
	background: var(--surface-2);
	border-radius: 0.65rem;
}
.view-toggle button,
.card-actions button {
	display: grid;
	place-items: center;
	width: 2rem;
	height: 2rem;
	background: transparent;
	border: 0;
	color: var(--color-secondary);
	border-radius: 0.5rem;
	cursor: pointer;
}
.view-toggle svg,
.card-actions svg {
	width: 1rem;
	height: 1rem;
}
.view-toggle button[aria-pressed='true'],
.view-toggle button:hover,
.card-actions button:hover {
	background: var(--surface-4);
	color: var(--color-contrast);
}
.card-actions .favorite[aria-pressed='true'] {
	color: #e99823;
}
.card-actions {
	margin-inline: 1rem;
	padding: 0.45rem 0;
	border-top: 1px solid var(--surface-4);
}
.card-actions small {
	margin-right: auto;
	color: var(--color-secondary);
	font-size: 0.75rem;
	white-space: nowrap;
}
.solara-library-card,
.solara-library-card :deep(.solara-instance-card) {
	background-color: var(--solara-panel);
}
.library-art {
	width: 100%;
	display: block;
	cursor: pointer;
	padding: 0;
	border: 0;
	height: 6.6rem;
	overflow: hidden;
}
.library-art:focus-visible {
	outline-offset: -3px;
}
.library-grid.rows {
	grid-template-columns: minmax(0, 1fr);
	gap: 0.6rem;
}
.rows .solara-library-card {
	display: grid;
	grid-template-columns: minmax(0, 1fr) auto;
	align-items: center;
}
.rows .library-art {
	display: none;
}
.rows .card-actions {
	border-top: none;
}
.rows .card-actions small {
	margin-right: 0.75rem;
}
@media (max-width: 760px) {
	.rows .card-actions small {
		display: none;
	}
}
.favorites-filter {
	display: flex;
	align-items: center;
	gap: 0.45rem;
	cursor: pointer;
	background: var(--color-bg-raised);
	color: var(--color-secondary);
	border: none;
	padding: 0.4rem 0.75rem;
	border-radius: 0.6rem;
	font-weight: 600;
	font-size: 0.8rem;
}
.favorites-filter[aria-pressed='true'] {
	color: var(--color-brand);
}
.favorites-filter[aria-pressed='true'] svg {
	fill: currentColor;
}
.library-grid {
	display: grid;
	grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
	gap: 0.9rem;
}
.filter-strip {
	padding-block: 1rem;
	border-block: 1px solid var(--surface-5);
}
.solara-library-card {
	border: 1px solid var(--surface-4);
}
.solara-library-card:hover {
	border-color: var(--color-brand);
}

.solara-oled-input {
	border: 1px solid transparent;
}

.solara-oled-input:focus {
	border-color: color-mix(in srgb, var(--color-brand) 60%, transparent);
}

.solara-library-card {
	transition:
		transform 0.22s cubic-bezier(0.22, 1, 0.36, 1),
		box-shadow 0.22s ease;
}

.solara-library-card:hover {
	transform: translateY(-2px);
	box-shadow: 0 12px 28px -16px rgba(0, 0, 0, 0.75);
}
</style>
