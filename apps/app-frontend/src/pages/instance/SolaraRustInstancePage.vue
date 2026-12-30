<script setup lang="ts">
import {
	BoxesIcon,
	ClockIcon,
	CopyIcon,
	DownloadIcon,
	FolderOpenIcon,
	MoreVerticalIcon,
	PlayIcon,
	RefreshCwIcon,
	SettingsIcon,
	SpinnerIcon,
	TerminalSquareIcon,
	TrashIcon,
	XIcon,
} from '@modrinth/assets'
import { TeleportOverflowMenu } from '@modrinth/ui'
import { Button, type ButtonMenuOption } from '@/solara-ui'
import dayjs from 'dayjs'
import relativeTime from 'dayjs/plugin/relativeTime'
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import DeskArt from '@/components/ui/DeskArt.vue'
import {
	clearSolaraRustLogs,
	deleteSolaraRustInstance,
	ensureSolaraRustLoaded,
	fetchSolaraRustInstanceDetails,
	installOrUpdateSolaraRustInstance,
	loadSolaraRustVersions,
	openSolaraRustFolder,
	playOrInstallSolaraRustInstance,
	solaraRustActiveId,
	solaraRustBusy,
	solaraRustError,
	solaraRustInstances,
	solaraRustLogsByInstance,
	solaraRustProgressPct,
	solaraRustProgressText,
	solaraRustStatus,
	type SolaraRustInstanceDetails,
	solaraRustVersions,
	updateSolaraRustInstance,
} from '@/features/instances/use-solara-rust'
import { copyToClipboard } from '@/helpers/utils.js'
import { useRootBreadcrumb } from '@/shared/breadcrumbs'

dayjs.extend(relativeTime)

type TabId = 'overview' | 'console' | 'files'

const route = useRoute()
const router = useRouter()

const instanceId = computed(() => String(route.params.id ?? ''))
const details = ref<SolaraRustInstanceDetails | null>(null)
const loadingDetails = ref(true)
const activeTab = ref<TabId>('overview')

const settingsDialog = ref<HTMLDialogElement>()
const deleteDialog = ref<HTMLDialogElement>()
const editName = ref('')
const editVersion = ref('')
const savingSettings = ref(false)
const deleting = ref(false)
const consoleContainer = ref<HTMLElement>()
const copiedLogs = ref(false)

const instance = computed(
	() =>
		details.value?.instance ??
		solaraRustInstances.value.find((item) => item.id === instanceId.value) ??
		null,
)

const isThisActive = computed(() => solaraRustActiveId.value === instanceId.value)
const isThisBusy = computed(() => isThisActive.value && solaraRustBusy.value)

const currentVersionInfo = computed(() =>
	solaraRustVersions.value.find((v) => v.version === instance.value?.game_version) ?? null,
)

const installedBuild = computed(
	() => details.value?.installed?.build ?? instance.value?.installed_build ?? null,
)

const latestBuild = computed(() => currentVersionInfo.value?.latest_build ?? null)

const isUpdateAvailable = computed(
	() =>
		!!latestBuild.value &&
		(!installedBuild.value || installedBuild.value !== latestBuild.value),
)

const lastPlayedRelative = computed(() =>
	instance.value?.last_played_at
		? dayjs.unix(instance.value.last_played_at).fromNow()
		: null,
)

const logs = computed(() => solaraRustLogsByInstance.value[instanceId.value] ?? [])

const playButtonLabel = computed(() => {
	if (isThisBusy.value) {
		if (solaraRustStatus.value === 'installing') return 'Downloading…'
		if (
			solaraRustProgressText.value &&
			!solaraRustProgressText.value.startsWith('Starting Solara-Rust')
		) {
			return 'Updating…'
		}
		return 'Running…'
	}
	return 'Play'
})

const versionOptions = computed(() => {
	const seen = new Set<string>()
	const list: { version: string; label: string }[] = []
	for (const v of solaraRustVersions.value) {
		if (seen.has(v.version)) continue
		seen.add(v.version)
		const suffix = v.codename ? ` · ${v.codename}` : ''
		list.push({ version: v.version, label: `Minecraft ${v.version}${suffix}` })
	}
	if (instance.value && !seen.has(instance.value.game_version)) {
		list.unshift({
			version: instance.value.game_version,
			label: `Minecraft ${instance.value.game_version}`,
		})
	}
	return list
})

const moreActions = computed<ButtonMenuOption[]>(() => [
	{
		id: 'update-check',
		label: isUpdateAvailable.value ? 'Download Latest Build' : 'Verify / Re-download Runtime',
		icon: RefreshCwIcon,
		disabled: solaraRustBusy.value,
		action: () => void runManualUpdate(false),
	},
	{
		id: 'fresh-download',
		label: 'Fresh Download Runtime',
		icon: DownloadIcon,
		disabled: solaraRustBusy.value,
		action: () => void runManualUpdate(true),
	},
	{
		id: 'open-folder',
		label: 'Open Game Folder',
		icon: FolderOpenIcon,
		action: () => void openSolaraRustFolder(instanceId.value),
	},
	{ type: 'divider' },
	{
		id: 'delete-instance',
		label: 'Delete Instance',
		icon: TrashIcon,
		tone: 'red',
		disabled: isThisBusy.value,
		action: () => deleteDialog.value?.showModal(),
	},
])

const breadcrumbLabel = computed(() => instance.value?.name ?? 'Solara-Rust')
useRootBreadcrumb({
	slot: 'root',
	id: 'library',
	label: 'Library',
	to: '/library',
	visual: { type: 'icon', component: BoxesIcon },
})

function formatBytes(bytes: number): string {
	if (bytes <= 0) return '—'
	if (bytes < 1024) return `${bytes} B`
	if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
	return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

async function refreshDetails() {
	if (!instanceId.value) return
	loadingDetails.value = true
	const data = await fetchSolaraRustInstanceDetails(instanceId.value)
	details.value = data
	loadingDetails.value = false
}

async function handlePlay() {
	if (!instance.value || solaraRustBusy.value) return
	await playOrInstallSolaraRustInstance(instance.value.id)
	await refreshDetails()
}

async function runManualUpdate(forceFresh: boolean) {
	if (!instance.value || solaraRustBusy.value) return
	await installOrUpdateSolaraRustInstance(instance.value.id, forceFresh)
	await refreshDetails()
}

function openSettings() {
	if (!instance.value) return
	editName.value = instance.value.name
	editVersion.value = instance.value.game_version
	void loadSolaraRustVersions()
	settingsDialog.value?.showModal()
}

async function saveSettings() {
	if (!instance.value || savingSettings.value) return
	const cleanName = editName.value.trim()
	if (!cleanName) return
	const versionChanged = editVersion.value !== instance.value.game_version
	savingSettings.value = true
	const updated = await updateSolaraRustInstance(instance.value.id, {
		name: cleanName,
		game_version: editVersion.value,
	})
	savingSettings.value = false
	if (!updated) return
	settingsDialog.value?.close()
	await refreshDetails()
	if (versionChanged) {
		await runManualUpdate(true)
	}
}

async function confirmDelete() {
	if (!instance.value || deleting.value) return
	deleting.value = true
	const ok = await deleteSolaraRustInstance(instance.value.id)
	deleting.value = false
	if (ok) {
		deleteDialog.value?.close()
		void router.push('/library')
	}
}

async function copyAllLogs() {
	if (!logs.value.length) return
	const text = logs.value.map((l) => `[${l.stream}] ${l.line}`).join('\n')
	await copyToClipboard(text)
	copiedLogs.value = true
	setTimeout(() => {
		copiedLogs.value = false
	}, 1500)
}

watch(
	() => logs.value.length,
	async () => {
		if (activeTab.value !== 'console') return
		await nextTick()
		if (consoleContainer.value) {
			consoleContainer.value.scrollTop = consoleContainer.value.scrollHeight
		}
	},
)

watch(
	instanceId,
	() => {
		activeTab.value = 'overview'
		void refreshDetails()
	},
	{ immediate: true },
)

onMounted(() => {
	ensureSolaraRustLoaded()
	void loadSolaraRustVersions()
})
</script>

<template>
	<div class="instance-desk flex h-full flex-col" :aria-label="breadcrumbLabel">
		<!-- Header matching standard Fabric / Vanilla instance page -->
		<div class="shrink-0 px-6 pt-5 pb-3">
			<section v-landscape-motion class="solara-instance-header solara-animate-in relative">
				<div class="flex flex-wrap items-center justify-between gap-4">
					<!-- Left: Icon + Title + Badges -->
					<div class="flex min-w-[min(18rem,100%)] flex-1 items-center gap-4">
						<div class="relative shrink-0">
							<div
								class="solara-header-icon flex size-16 items-center justify-center rounded-2xl border border-solid border-surface-5 bg-surface-3 text-brand"
							>
								<BoxesIcon class="size-8" aria-hidden="true" />
							</div>
							<span
								v-if="isThisBusy"
								class="absolute -bottom-1 -right-1 flex size-4 items-center justify-center rounded-full bg-bg"
								aria-label="Instance busy"
							>
								<span class="size-2.5 animate-pulse rounded-full bg-brand" />
							</span>
						</div>

						<div class="flex min-w-0 flex-col gap-1.5">
							<div class="flex flex-wrap items-center gap-2.5">
								<h1
									class="m-0 truncate text-2xl font-extrabold leading-tight tracking-tight text-contrast"
								>
									{{ instance?.name ?? 'Solara-Rust Instance' }}
								</h1>
								<span
									v-if="isThisBusy"
									class="inline-flex items-center gap-1.5 rounded-full bg-brand/15 px-2.5 py-0.5 text-[11px] font-bold text-brand"
								>
									<span class="size-1.5 animate-pulse rounded-full bg-brand" />
									{{ playButtonLabel }}
								</span>
							</div>

							<div class="flex flex-wrap items-center gap-2 text-xs font-medium text-secondary">
								<span
									v-tooltip="'Solara-Rust native client and Minecraft version'"
									class="inline-flex items-center gap-1.5 rounded-lg bg-bg-raised px-2.5 py-1 font-semibold text-contrast"
								>
									<BoxesIcon class="size-3.5 shrink-0 text-brand" aria-hidden="true" />
									<span>Solara-Rust · {{ instance?.game_version ?? '—' }}</span>
								</span>

								<span
									v-tooltip="'Auto-managed build — always updates to latest on launch'"
									class="inline-flex items-center gap-1.5 rounded-lg bg-bg-raised px-2.5 py-1"
								>
									<RefreshCwIcon class="size-3.5 shrink-0 text-secondary" aria-hidden="true" />
									<span>
										{{ installedBuild ? `Build ${installedBuild}` : 'Latest build pending' }}
									</span>
								</span>

								<span
									v-if="lastPlayedRelative"
									v-tooltip="'Last launched'"
									class="inline-flex items-center gap-1.5 rounded-lg bg-bg-raised px-2.5 py-1"
								>
									<ClockIcon class="size-3.5 shrink-0 text-secondary" aria-hidden="true" />
									<span>{{ lastPlayedRelative }}</span>
								</span>
								<span
									v-else
									class="inline-flex items-center gap-1.5 rounded-lg bg-bg-raised px-2.5 py-1"
								>
									<ClockIcon class="size-3.5 shrink-0 text-secondary" aria-hidden="true" />
									<span>Ready</span>
								</span>
							</div>
						</div>
					</div>

					<!-- Right: Desk art + Play / Folder / Settings / More -->
					<DeskArt kind="camp" />
					<div class="profile-actions flex flex-wrap items-center gap-2">
						<Button
							type="colored"
							color="brand"
							size="md"
							native-type="button"
							:disabled="!instance || solaraRustBusy"
							class="solara-play-btn !rounded-xl !px-5 !font-bold"
							@click="handlePlay"
						>
							<SpinnerIcon v-if="isThisBusy" class="size-4 animate-spin" aria-hidden="true" />
							<PlayIcon v-else class="size-4" aria-hidden="true" />
							<span>{{ playButtonLabel }}</span>
						</Button>

						<button
							v-tooltip="'Open instance game folder'"
							type="button"
							class="solara-raised-btn inline-flex h-10 cursor-pointer items-center gap-1.5 rounded-xl border-0 bg-bg-raised px-3.5 text-sm font-semibold text-contrast transition-all"
							:disabled="!instance"
							@click="openSolaraRustFolder(instanceId)"
						>
							<FolderOpenIcon class="size-4 text-secondary" aria-hidden="true" />
							<span class="hidden md:inline">Folder</span>
						</button>

						<button
							v-tooltip="'Instance settings (name & Minecraft version)'"
							type="button"
							class="solara-raised-btn inline-flex h-10 cursor-pointer items-center gap-1.5 rounded-xl border-0 bg-bg-raised px-3.5 text-sm font-semibold text-contrast transition-all"
							:disabled="!instance"
							@click="openSettings"
						>
							<SettingsIcon class="size-4 text-secondary" aria-hidden="true" />
							<span class="hidden md:inline">Settings</span>
						</button>

						<TeleportOverflowMenu
							type="base"
							size="md"
							label="More options"
							tooltip="More options"
							:options="moreActions"
							class="!rounded-xl"
						>
							<MoreVerticalIcon />
						</TeleportOverflowMenu>
					</div>
				</div>

				<!-- Inline Progress Bar -->
				<div
					v-if="isThisActive && solaraRustProgressText"
					class="mt-4 flex flex-col gap-1.5 rounded-xl border border-solid border-surface-5 bg-surface-1 px-4 py-3"
					role="status"
				>
					<div class="flex items-center justify-between gap-2 text-xs font-medium text-contrast">
						<span class="truncate">{{ solaraRustProgressText }}</span>
						<span v-if="solaraRustProgressPct !== null" class="shrink-0 font-bold text-brand">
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

				<p
					v-if="solaraRustError"
					class="mb-0 mt-3 rounded-xl border border-solid border-red/40 bg-red/10 px-4 py-2.5 text-sm text-red"
					role="alert"
				>
					{{ solaraRustError }}
				</p>
			</section>
		</div>

		<!-- Tabs matching standard instance page -->
		<div class="shrink-0 px-6">
			<div class="solara-instance-tabs flex flex-wrap items-center justify-between gap-2 pb-2.5">
				<nav
					aria-label="Solara-Rust instance sections"
					class="inline-flex max-w-full flex-wrap items-center gap-1"
				>
					<button
						type="button"
						:aria-current="activeTab === 'overview' ? 'page' : undefined"
						:class="[
							'inline-flex cursor-pointer items-center gap-1.5 rounded-xl border-0 px-3.5 py-2 text-[13px] font-semibold transition-all duration-150',
							activeTab === 'overview'
								? 'bg-bg-raised text-contrast shadow-sm'
								: 'bg-transparent text-secondary hover:bg-bg-raised/60 hover:text-contrast',
						]"
						@click="activeTab = 'overview'"
					>
						<BoxesIcon
							:class="['size-4 shrink-0', activeTab === 'overview' ? 'text-brand' : 'opacity-75']"
							aria-hidden="true"
						/>
						<span>Runtime & Overview</span>
					</button>

					<button
						type="button"
						:aria-current="activeTab === 'files' ? 'page' : undefined"
						:class="[
							'inline-flex cursor-pointer items-center gap-1.5 rounded-xl border-0 px-3.5 py-2 text-[13px] font-semibold transition-all duration-150',
							activeTab === 'files'
								? 'bg-bg-raised text-contrast shadow-sm'
								: 'bg-transparent text-secondary hover:bg-bg-raised/60 hover:text-contrast',
						]"
						@click="
							activeTab = 'files';
							void refreshDetails()
						"
					>
						<FolderOpenIcon
							:class="['size-4 shrink-0', activeTab === 'files' ? 'text-brand' : 'opacity-75']"
							aria-hidden="true"
						/>
						<span>Files</span>
					</button>

					<button
						type="button"
						:aria-current="activeTab === 'console' ? 'page' : undefined"
						:class="[
							'inline-flex cursor-pointer items-center gap-1.5 rounded-xl border-0 px-3.5 py-2 text-[13px] font-semibold transition-all duration-150',
							activeTab === 'console'
								? 'bg-bg-raised text-contrast shadow-sm'
								: 'bg-transparent text-secondary hover:bg-bg-raised/60 hover:text-contrast',
						]"
						@click="activeTab = 'console'"
					>
						<TerminalSquareIcon
							:class="['size-4 shrink-0', activeTab === 'console' ? 'text-brand' : 'opacity-75']"
							aria-hidden="true"
						/>
						<span>Console</span>
					</button>
				</nav>
			</div>
		</div>

		<!-- Workspace Body -->
		<div class="instance-workspace min-h-0 flex-1 overflow-y-auto px-6 pt-3 pb-6">
			<div v-if="loadingDetails && !instance" class="flex items-center gap-2 py-12 text-secondary">
				<SpinnerIcon class="size-5 animate-spin text-brand" aria-hidden="true" />
				<span class="text-sm">Loading instance…</span>
			</div>

			<div
				v-else-if="!instance"
				class="flex flex-col items-start gap-3 rounded-2xl border border-solid border-surface-5 bg-surface-2 p-6"
			>
				<h2 class="m-0 text-lg font-bold text-contrast">Instance not found</h2>
				<p class="m-0 text-sm text-secondary">
					This Solara-Rust instance may have been deleted.
				</p>
				<Button type="outlined" @click="router.push('/library')">Back to Library</Button>
			</div>

			<!-- Overview Tab -->
			<div v-else-if="activeTab === 'overview'" class="flex flex-col gap-4">
				<div class="grid gap-3 md:grid-cols-3">
					<div class="rounded-2xl border border-solid border-surface-5 bg-surface-2 p-4">
						<div class="text-xs font-semibold uppercase tracking-wider text-secondary">
							Minecraft Version
						</div>
						<div class="mt-1.5 text-xl font-extrabold text-contrast">
							{{ instance.game_version }}
						</div>
						<p class="m-0 mt-1 text-xs text-secondary">
							Changeable anytime in Settings.
						</p>
					</div>

					<div class="rounded-2xl border border-solid border-surface-5 bg-surface-2 p-4">
						<div class="text-xs font-semibold uppercase tracking-wider text-secondary">
							Build (Auto-Managed)
						</div>
						<div class="mt-1.5 flex items-center gap-2">
							<span class="text-xl font-extrabold text-contrast">
								{{ installedBuild ?? 'Not installed' }}
							</span>
							<span
								v-if="latestBuild && installedBuild === latestBuild"
								class="rounded-full bg-brand/15 px-2 py-0.5 text-[11px] font-bold text-brand"
							>
								Latest
							</span>
							<span
								v-else-if="isUpdateAvailable"
								class="rounded-full bg-orange/15 px-2 py-0.5 text-[11px] font-bold text-orange"
							>
								Update ready: {{ latestBuild }}
							</span>
						</div>
						<p class="m-0 mt-1 text-xs text-secondary">
							Always updates to the latest build for {{ instance.game_version }} on launch.
						</p>
					</div>

					<div class="rounded-2xl border border-solid border-surface-5 bg-surface-2 p-4">
						<div class="text-xs font-semibold uppercase tracking-wider text-secondary">
							Runtime Isolation
						</div>
						<div class="mt-1.5 text-xl font-extrabold text-contrast">
							{{ details?.bundle_ready ? 'Verified' : 'Needs download' }}
						</div>
						<p class="m-0 mt-1 text-xs text-secondary">
							Freshly downloaded inside this instance — never reused from other instances.
						</p>
					</div>
				</div>

				<div class="rounded-2xl border border-solid border-surface-5 bg-surface-2 p-5">
					<div class="flex flex-wrap items-center justify-between gap-3">
						<div>
							<h2 class="m-0 text-base font-bold text-contrast">Instance Folders</h2>
							<p class="m-0 mt-1 text-xs text-secondary">
								All saves, mods, screenshots, and runtime binaries stay strictly inside this
								instance directory.
							</p>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							<Button
								type="outlined"
								size="sm"
								:disabled="solaraRustBusy"
								@click="runManualUpdate(false)"
							>
								<RefreshCwIcon class="size-3.5" aria-hidden="true" />
								<span>{{ isUpdateAvailable ? 'Update Now' : 'Check Updates' }}</span>
							</Button>
							<Button type="outlined" size="sm" @click="openSettings">
								<SettingsIcon class="size-3.5" aria-hidden="true" />
								<span>Change Version</span>
							</Button>
						</div>
					</div>
					<div class="mt-4 flex flex-wrap gap-2">
						<button
							v-for="sub in ['saves', 'horizon-mods', 'screenshots', 'logs']"
							:key="sub"
							type="button"
							class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-solid border-surface-5 bg-surface-1 px-3 py-2 text-xs font-semibold text-contrast transition-colors hover:border-brand"
							@click="openSolaraRustFolder(instanceId, sub)"
						>
							<FolderOpenIcon class="size-3.5 text-brand" aria-hidden="true" />
							<span>{{ sub }}</span>
						</button>
					</div>
					<p
						v-if="details?.instance_dir"
						class="m-0 mt-3 truncate rounded-lg bg-surface-1 px-3 py-2 font-mono text-[11px] text-secondary"
						:title="details.instance_dir"
					>
						{{ details.instance_dir }}
					</p>
				</div>
			</div>

			<!-- Files Tab -->
			<div
				v-else-if="activeTab === 'files'"
				class="flex flex-col gap-3 rounded-2xl border border-solid border-surface-5 bg-surface-2 p-5"
			>
				<div class="flex flex-wrap items-center justify-between gap-2">
					<div>
						<h2 class="m-0 text-base font-bold text-contrast">Instance Files</h2>
						<p class="m-0 mt-0.5 text-xs text-secondary">
							Top-level contents inside this isolated Solara-Rust instance.
						</p>
					</div>
					<div class="flex items-center gap-2">
						<Button type="outlined" size="sm" @click="refreshDetails">
							<RefreshCwIcon class="size-3.5" aria-hidden="true" />
							<span>Refresh</span>
						</Button>
						<Button type="outlined" size="sm" @click="openSolaraRustFolder(instanceId)">
							<FolderOpenIcon class="size-3.5" aria-hidden="true" />
							<span>Open Folder</span>
						</Button>
					</div>
				</div>

				<div
					v-if="!details?.files.length"
					class="rounded-xl bg-surface-1 px-4 py-8 text-center text-sm text-secondary"
				>
					No files yet. Launch this instance to download its runtime and prepare game data.
				</div>
				<ul v-else class="m-0 flex list-none flex-col divide-y divide-surface-4 p-0">
					<li
						v-for="entry in details.files"
						:key="entry.name"
						class="flex items-center justify-between gap-3 py-2.5 text-sm"
					>
						<button
							type="button"
							class="flex min-w-0 cursor-pointer items-center gap-2.5 border-0 bg-transparent p-0 text-left text-contrast hover:text-brand"
							@click="
								entry.is_dir
									? openSolaraRustFolder(instanceId, entry.name)
									: openSolaraRustFolder(instanceId)
							"
						>
							<FolderOpenIcon
								v-if="entry.is_dir"
								class="size-4 shrink-0 text-brand"
								aria-hidden="true"
							/>
							<BoxesIcon v-else class="size-4 shrink-0 text-secondary" aria-hidden="true" />
							<span class="truncate font-medium">{{ entry.name }}</span>
						</button>
						<span class="shrink-0 text-xs text-secondary">
							{{ entry.is_dir ? 'Folder' : formatBytes(entry.size) }}
						</span>
					</li>
				</ul>
			</div>

			<!-- Console Tab -->
			<div
				v-else-if="activeTab === 'console'"
				class="flex h-full min-h-[18rem] flex-col gap-3 rounded-2xl border border-solid border-surface-5 bg-surface-2 p-4"
			>
				<div class="flex flex-wrap items-center justify-between gap-2">
					<h2 class="m-0 text-base font-bold text-contrast">Console Output</h2>
					<div class="flex items-center gap-2">
						<Button type="outlined" size="sm" :disabled="!logs.length" @click="copyAllLogs">
							<CopyIcon class="size-3.5" aria-hidden="true" />
							<span>{{ copiedLogs ? 'Copied' : 'Copy' }}</span>
						</Button>
						<Button
							type="outlined"
							size="sm"
							:disabled="!logs.length"
							@click="clearSolaraRustLogs(instanceId)"
						>
							<span>Clear</span>
						</Button>
					</div>
				</div>
				<div
					ref="consoleContainer"
					class="min-h-0 flex-1 overflow-y-auto rounded-xl border border-solid border-surface-5 bg-surface-1 p-3 font-mono text-xs leading-relaxed"
				>
					<p v-if="!logs.length" class="m-0 text-secondary">
						No console output yet. Start this instance to view live Solara-Rust logs.
					</p>
					<div
						v-for="(entry, idx) in logs"
						:key="idx"
						:class="entry.stream === 'stderr' ? 'text-red' : 'text-contrast'"
						class="whitespace-pre-wrap break-all"
					>
						{{ entry.line }}
					</div>
				</div>
			</div>
		</div>

		<!-- Settings Modal: edit name & MC version ONLY (build is strictly auto-managed) -->
		<dialog
			ref="settingsDialog"
			class="sr-dialog"
			aria-labelledby="sr-settings-title"
			@click.self="settingsDialog?.close()"
		>
			<form class="flex flex-col gap-4 p-5" @submit.prevent="saveSettings">
				<header class="flex items-center justify-between gap-3">
					<h2 id="sr-settings-title" class="m-0 text-lg font-extrabold text-contrast">
						Solara-Rust Settings
					</h2>
					<button
						type="button"
						aria-label="Close settings"
						class="flex size-8 cursor-pointer items-center justify-center rounded-lg border-0 bg-surface-4 text-contrast hover:bg-surface-5"
						@click="settingsDialog?.close()"
					>
						<XIcon class="size-4" aria-hidden="true" />
					</button>
				</header>

				<label class="flex flex-col gap-1.5 text-sm font-semibold text-contrast">
					<span>Instance Name</span>
					<input
						v-model="editName"
						type="text"
						maxlength="48"
						required
						class="rounded-xl border border-solid border-surface-5 bg-surface-1 px-3 py-2 text-sm text-contrast focus:border-brand focus:outline-none"
					/>
				</label>

				<label class="flex flex-col gap-1.5 text-sm font-semibold text-contrast">
					<span>Minecraft Version</span>
					<select
						v-model="editVersion"
						class="rounded-xl border border-solid border-surface-5 bg-surface-1 px-3 py-2 text-sm text-contrast focus:border-brand focus:outline-none"
					>
						<option v-for="opt in versionOptions" :key="opt.version" :value="opt.version">
							{{ opt.label }}
						</option>
					</select>
					<span class="text-xs font-normal text-secondary">
						Changing the version clears this instance's old runtime only (saves stay safe) and
						downloads the latest build for the new version.
					</span>
				</label>

				<div class="rounded-xl border border-solid border-surface-5 bg-surface-1 px-3.5 py-2.5">
					<div class="text-xs font-semibold uppercase tracking-wider text-secondary">
						Build (Auto-Updated)
					</div>
					<div class="mt-1 text-sm font-semibold text-contrast">
						Latest build for {{ editVersion || instance?.game_version }}
						<span v-if="installedBuild && editVersion === instance?.game_version" class="text-secondary">
							· currently {{ installedBuild }}
						</span>
					</div>
					<p class="m-0 mt-0.5 text-xs text-secondary">
						Builds cannot be changed manually — every launch checks and updates to the latest build
						for your selected Minecraft version.
					</p>
				</div>

				<div class="flex items-center justify-end gap-2 pt-1">
					<Button type="outlined" @click="settingsDialog?.close()">Cancel</Button>
					<Button
						type="colored"
						color="brand"
						native-type="submit"
						:disabled="savingSettings || !editName.trim()"
					>
						{{ savingSettings ? 'Saving…' : 'Save Settings' }}
					</Button>
				</div>
			</form>
		</dialog>

		<!-- Delete Confirmation Modal -->
		<dialog
			ref="deleteDialog"
			class="sr-dialog"
			aria-labelledby="sr-delete-title"
			@click.self="deleteDialog?.close()"
		>
			<div class="flex flex-col gap-4 p-5">
				<h2 id="sr-delete-title" class="m-0 text-lg font-extrabold text-contrast">
					Delete {{ instance?.name }}?
				</h2>
				<p class="m-0 text-sm text-secondary">
					This permanently removes this instance's saves, screenshots, mods, and isolated runtime
					files. Other Solara-Rust instances will not be affected.
				</p>
				<div class="flex items-center justify-end gap-2">
					<Button type="outlined" @click="deleteDialog?.close()">Cancel</Button>
					<Button
						type="colored"
						color="red"
						:disabled="deleting"
						@click="confirmDelete"
					>
						{{ deleting ? 'Deleting…' : 'Delete Instance' }}
					</Button>
				</div>
			</div>
		</dialog>
	</div>
</template>

<style scoped>
.solara-header-icon {
	box-shadow: 0 8px 24px -10px rgba(0, 0, 0, 0.55);
}

.solara-raised-btn:hover:not(:disabled) {
	background-color: var(--surface-4);
}

.sr-dialog {
	border: 1px solid var(--surface-5);
	background: var(--solara-panel);
	border-radius: 1.2rem;
	color: var(--color-contrast);
	padding: 0;
	margin: auto;
	width: min(30rem, 92vw);
}

.sr-dialog::backdrop {
	background: #03050bb0;
}
</style>
