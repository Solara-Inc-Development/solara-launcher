<script setup lang="ts">
import DeskArt from '@/components/ui/DeskArt.vue'
import {
	CodeIcon,
	CoffeeIcon,
	GaugeIcon,
	PaintbrushIcon,
	SolaraIcon,
	ToggleRightIcon,
	WindowIcon,
	WrenchIcon,
	XIcon,
} from '@modrinth/assets'
import {
	commonMessages,
	commonSettingsMessages,
	defineMessage,
	defineMessages,
	NewModal,
	ProgressBar,
	UnsavedChangesPopup,
	useVIntl,
} from '@modrinth/ui'
import { injectNotificationManager } from '@/solara-ui'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { getVersion } from '@tauri-apps/api/app'
import { computed, defineAsyncComponent, ref } from 'vue'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import { useTheme } from '@/composables/use-theme.ts'
import type { InstanceDefaultsTab } from '@/features/settings/settings-actions'
import { appSettingsKeys, appSettingsQueryOptions, set } from '@/helpers/settings.ts'
import { injectAppUpdateDownloadProgress } from '@/providers/download-progress.ts'
import { useUnsavedChangesHost } from '@/shared/unsaved-changes/use-unsaved-changes-host'

import { provideAppSettingsModal } from './context'

const AppearanceSettings = defineAsyncComponent(() => import('@/features/settings/display/appearance-settings.vue'))
const FeatureFlagSettings = defineAsyncComponent(() => import('@/features/settings/display/feature-flag-settings.vue'))
const JavaAndMemorySettings = defineAsyncComponent(() => import('@/features/settings/instance-defaults/java-and-memory-settings/index.vue'))
const LaunchHooksSettings = defineAsyncComponent(() => import('@/features/settings/instance-defaults/launch-hooks-settings.vue'))
const WindowSettings = defineAsyncComponent(() => import('@/features/settings/instance-defaults/window-settings.vue'))
const ResourceManagementSettings = defineAsyncComponent(() => import('@/features/settings/system/resource-management-settings/index.vue'))
const TroubleshootingSettings = defineAsyncComponent(() => import('@/features/settings/system/troubleshooting-settings.vue'))

const DeveloperOptions = defineAsyncComponent(() => import('@/features/settings/system/developer-options.vue'))
const switchingChannel = ref(false)
const appSettings = useAppSettings()
const appTheme = useTheme()

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const queryClient = useQueryClient()

const devModeCounter = ref(0)
const selectedTab = ref(0)
const contentScrollRef = ref<HTMLElement | null>(null)

const developerModeEnabled = defineMessage({
	id: 'app.settings.developer-mode-enabled',
	defaultMessage: 'Developer mode enabled.',
})

const tabCategories = defineMessages({
	display: {
		id: 'settings.sidebar.label.display',
		defaultMessage: 'Display',
	},
	instanceDefaults: {
		id: 'app.settings.sidebar.label.instance-defaults',
		defaultMessage: 'Instance defaults',
	},
	system: {
		id: 'app.settings.sidebar.label.system',
		defaultMessage: 'System',
	},
})

const tabs = [
	{
		id: 'theme',
		name: defineMessage({
			id: 'app.settings.tabs.theme',
			defaultMessage: 'Theme & Presence',
		}),
		subtitle: 'Customize appearance, theme, Discord Rich Presence, and visual preferences.',
		category: tabCategories.display,
		icon: PaintbrushIcon,
		content: AppearanceSettings,
	},
	{
		id: 'flags',
		name: commonSettingsMessages.featureFlags,
		subtitle: 'Toggle experimental developer flags for Solara Launcher.',
		category: tabCategories.display,
		icon: ToggleRightIcon,
		content: FeatureFlagSettings,
		developerOnly: true,
	},
	{
		id: 'java',
		name: defineMessage({
			id: 'app.settings.tabs.java-and-memory',
			defaultMessage: 'Java & Memory',
		}),
		subtitle: 'Configure default Java runtimes, RAM allocation, and JVM flags for new instances.',
		category: tabCategories.instanceDefaults,
		icon: CoffeeIcon,
		content: JavaAndMemorySettings,
	},
	{
		id: 'window',
		name: defineMessage({
			id: 'app.settings.tabs.window',
			defaultMessage: 'Game Window',
		}),
		subtitle: 'Set default fullscreen mode and window resolution when launching Minecraft.',
		category: tabCategories.instanceDefaults,
		icon: WindowIcon,
		content: WindowSettings,
	},
	{
		id: 'hooks',
		name: defineMessage({
			id: 'app.settings.tabs.launch-hooks',
			defaultMessage: 'Launch Hooks',
		}),
		subtitle: 'Run optional pre-launch, wrapper, or post-exit commands across instances.',
		category: tabCategories.instanceDefaults,
		icon: CodeIcon,
		content: LaunchHooksSettings,
	},
	{
		id: 'resources',
		name: defineMessage({
			id: 'app.settings.tabs.resources',
			defaultMessage: 'Storage & Resources',
		}),
		subtitle: 'Manage Solara Launcher folders, cache limits, and concurrent downloads.',
		category: tabCategories.system,
		icon: GaugeIcon,
		content: ResourceManagementSettings,
	},
	{
		id: 'troubleshooting',
		name: defineMessage({
			id: 'app.settings.tabs.troubleshooting',
			defaultMessage: 'Troubleshooting',
		}),
		subtitle: 'Export debug logs, open backups, and diagnose launcher or connection issues.',
		category: tabCategories.system,
		icon: WrenchIcon,
		content: TroubleshootingSettings,
	},
	{
		id: 'developer',
		name: defineMessage({
			id: 'app.settings.tabs.developer-options',
			defaultMessage: 'Developer Options',
		}),
		subtitle: 'Choose Standard or Alpha releases and check for updates.',
		category: tabCategories.system,
		icon: CodeIcon,
		content: DeveloperOptions,
	},
]

const availableTabs = computed(() =>
	tabs.filter((tab) => !tab.developerOnly || appSettings.devMode),
)

const filterTabs = ref('')
const groupedTabs = computed(() => {
	const groups: Array<{ category: string; items: Array<{ tab: (typeof tabs)[number]; index: number }> }> = []
	availableTabs.value.forEach((tab, index) => {
		const category = formatMessage(tab.category)
		const needle = filterTabs.value.trim().toLowerCase()
		if (needle && ![category, formatMessage(tab.name), tab.subtitle, tab.id === 'theme' ? 'scenery motion background wallpaper weather rain snow' : ''].join(' ').toLowerCase().includes(needle)) return
		let group = groups.find((g) => g.category === category)
		if (!group) {
			group = { category, items: [] }
			groups.push(group)
		}
		group.items.push({ tab, index })
	})
	return groups
})

const activeTab = computed(() => availableTabs.value[selectedTab.value] ?? availableTabs.value[0])

const modal = ref<InstanceType<typeof NewModal> | null>(null)
const {
	popup: unsavedChangesPopup,
	original: originalUnsavedChangesState,
	modified: modifiedUnsavedChangesState,
	saving: savingUnsavedChanges,
	hasUnsavedChanges,
	canLeave: canLeaveCurrentTab,
	register: registerUnsavedChangesController,
	reset: resetUnsavedChanges,
	save: saveUnsavedChanges,
} = useUnsavedChangesHost()

function setTab(index: number) {
	if (switchingChannel.value || index === selectedTab.value) return
	if (!canLeaveCurrentTab()) return
	const clamped = Math.max(0, Math.min(index, availableTabs.value.length - 1))
	selectedTab.value = clamped
	if (contentScrollRef.value) {
		contentScrollRef.value.scrollTop = 0
	}
}

function close(): boolean {
	if (switchingChannel.value || !canLeaveCurrentTab()) return false
	modal.value?.hide()
	return true
}

function handleBeforeHide(): boolean {
	if (switchingChannel.value || !canLeaveCurrentTab()) return false
	filterTabs.value = ''
	return true
}

provideAppSettingsModal({
	close,
	registerUnsavedChangesController,
})

function openAtIndex(index?: number) {
	if (typeof index === 'number' && index >= 0 && index < availableTabs.value.length) {
		selectedTab.value = index
	} else if (selectedTab.value >= availableTabs.value.length) {
		selectedTab.value = 0
	}
	modal.value?.show()
}

function show() {
	openAtIndex(0)
}

function showProfile(): void {
	openAtIndex(0)
}

function showFeatureFlags(): void {
	const featureFlagsTabIndex = availableTabs.value.findIndex(
		(tab) => tab.content === FeatureFlagSettings,
	)
	openAtIndex(featureFlagsTabIndex >= 0 ? featureFlagsTabIndex : 0)
}

function showSyncedOptions(): void {
	openAtIndex(0)
}

function showInstanceDefaults(tab: InstanceDefaultsTab): void {
	const content = {
		java: JavaAndMemorySettings,
		window: WindowSettings,
		hooks: LaunchHooksSettings,
	}[tab]
	const tabIndex = availableTabs.value.findIndex((t) => t.content === content)
	openAtIndex(tabIndex >= 0 ? tabIndex : 0)
}

defineExpose({ show, showProfile, showFeatureFlags, showSyncedOptions, showInstanceDefaults })

const { progress, version: downloadingVersion } = injectAppUpdateDownloadProgress()

const { data: appInfo } = useQuery({
	queryKey: ['app-info'],
	networkMode: 'always',
	queryFn: async () => ({
		version: await getVersion(),
	}),
	staleTime: Infinity,
})

const developerModeMutation = useMutation({
	networkMode: 'always',
	mutationKey: appSettingsKeys.update,
	scope: { id: 'app-settings' },
	mutationFn: async (enabled: boolean) => {
		const settings = await queryClient.fetchQuery(appSettingsQueryOptions())
		const nextSettings = { ...settings, developer_mode: enabled }
		await set(nextSettings)
		return nextSettings
	},
	onMutate: () => queryClient.cancelQueries({ queryKey: appSettingsKeys.all }),
	onSuccess: (settings) => {
		const previousTab = availableTabs.value[selectedTab.value]

		queryClient.setQueryData(appSettingsKeys.all, settings)
		appSettings.devMode = settings.developer_mode

		const nextIdx = previousTab ? availableTabs.value.indexOf(previousTab) : -1
		selectedTab.value = nextIdx >= 0 ? nextIdx : 0
	},
	onError: handleError,
	onSettled: () => queryClient.invalidateQueries({ queryKey: appSettingsKeys.all }),
})

function devModeCount() {
	if (developerModeMutation.isPending.value) return
	devModeCounter.value++
	if (devModeCounter.value > 5) {
		devModeCounter.value = 0
		developerModeMutation.mutate(!appSettings.devMode)
	}
}

const messages = defineMessages({
	downloading: {
		id: 'app.settings.downloading',
		defaultMessage: 'Downloading v{version}',
	},
	appVersion: {
		id: 'app.settings.app-version',
		defaultMessage: 'Solara Launcher {version}',
	},
	developerModeButtonLabel: {
		id: 'app.settings.developer-mode-button.label',
		defaultMessage: 'Toggle developer mode',
	},
})
</script>

<template>
	<NewModal
		ref="modal"
		hide-header
		no-padding
		max-width="63rem"
		width="min(63rem, calc(100vw - 3rem))"
		:on-hide="handleBeforeHide"
	>
		<div class="solara-app-settings-shell">

			<div class="solara-app-settings-body">
				<!-- Left Solara Navigation Sidebar -->
				<aside class="solara-app-settings-sidebar">
					<div class="solara-app-settings-brand-card preference-badge">
						<div class="solara-brand-emblem">
							<SolaraIcon class="size-6 text-brand" />
						</div>
						<div class="min-w-0 flex-1">
							<div class="text-sm font-extrabold text-contrast tracking-tight truncate">
								Solara {{ formatMessage(commonMessages.settingsLabel) }}
							</div>
							<div class="text-[11px] font-semibold text-brand truncate">
								{{ appInfo?.version ? `V-${appInfo.version}` : 'Desktop Preferences' }}
							</div>
						</div>
					</div>

					<input v-model="filterTabs" class="filter-tabs" type="search" placeholder="Find settings" aria-label="Find settings"
						@keydown.enter.prevent="groupedTabs[0]?.items.length && setTab(groupedTabs[0].items[0].index)" />
					<nav class="solara-app-settings-nav" aria-label="Solara Settings">
						<p v-if="!groupedTabs.length" class="text-secondary text-sm px-2">No matching settings</p>
						<div v-for="group in groupedTabs" :key="group.category" class="flex flex-col gap-1">
							<span class="px-2.5 pt-2 pb-1 text-[10px] font-bold uppercase tracking-[0.12em] text-secondary/75">
								{{ group.category }}
							</span>
							<button
								v-for="{ tab, index } in group.items"
								:key="tab.id"
								type="button"
								class="solara-app-settings-tab"
								:aria-current="selectedTab === index ? 'page' : undefined"
								:class="{ 'is-active': selectedTab === index }"
								@click="setTab(index)"
							>
								<span v-if="selectedTab === index" class="solara-tab-indicator" aria-hidden="true" />
								<component :is="tab.icon" class="size-4 shrink-0" />
								<span class="truncate">{{ formatMessage(tab.name) }}</span>
							</button>
						</div>
					</nav>

					<div class="solara-app-settings-footer">
						<div v-if="progress > 0 && progress < 1" class="mb-2.5 rounded-xl bg-bg-raised p-2.5">
							<p class="text-[11px] font-semibold text-brand m-0 mb-1.5">
								{{ formatMessage(messages.downloading, { version: downloadingVersion }) }}
							</p>
							<ProgressBar :progress="progress" />
						</div>
						<p v-if="appSettings.devMode" class="text-[11px] text-brand font-bold m-0 mb-2">
							{{ formatMessage(developerModeEnabled) }}
						</p>
						<div class="flex items-center gap-2.5">
							<button
								type="button"
								:aria-label="formatMessage(messages.developerModeButtonLabel)"
								:disabled="developerModeMutation.isPending.value"
								class="p-1.5 rounded-lg bg-bg-raised border-0 cursor-pointer flex items-center justify-center transition-colors hover:bg-surface-4"
								:class="appSettings.devMode ? 'text-brand' : 'text-secondary'"
								@click="devModeCount"
							>
								<SolaraIcon aria-hidden="true" class="size-4" />
							</button>
							<div v-if="appInfo" class="min-w-0">
								<p class="m-0 text-xs font-semibold text-contrast truncate">
									{{ formatMessage(messages.appVersion, { version: appInfo.version }) }}
								</p>
								<p class="m-0 text-[10px] text-secondary/70">
									{{ appTheme.active === 'light' ? 'White Theme' : 'Pure OLED Edition' }}
								</p>
							</div>
						</div>
					</div>
				</aside>

				<!-- Right Pure-OLED Stage -->
				<section class="solara-app-settings-stage">
					<header v-landscape-motion class="solara-app-settings-header preferences-title" :data-tab="activeTab.id">
						<div class="min-w-0">
							<h2 class="m-0 text-lg font-extrabold text-contrast tracking-tight flex items-center gap-2">
								<component :is="activeTab.icon" class="size-5 text-brand shrink-0" />
								<span>{{ formatMessage(activeTab.name) }}</span>
							</h2>
							<p class="m-0 mt-0.5 text-xs text-secondary truncate">
								{{ activeTab.subtitle }}
							</p>
						</div>
						<DeskArt :key="activeTab.id" :kind="activeTab.id === 'resources' ? 'parcel' : activeTab.id === 'theme' ? 'studio' : 'bench'" />
						<button
							type="button"
							class="solara-close-btn"
							aria-label="Close settings"
							@click="close"
						>
							<XIcon class="size-4" />
						</button>
					</header>

					<div ref="contentScrollRef" class="solara-app-settings-content">
						<Suspense>
							<DeveloperOptions v-if="activeTab.id === 'developer'" @switching="switchingChannel = $event" />
							<component v-else :is="activeTab.content" :key="activeTab.id" />
							<template #fallback>
								<div class="flex items-center justify-center py-12 text-sm text-secondary">
									Loading settings...
								</div>
							</template>
						</Suspense>
					</div>

					<div v-if="hasUnsavedChanges" class="solara-unsaved-dock">
						<UnsavedChangesPopup
							ref="unsavedChangesPopup"
							:original="originalUnsavedChangesState"
							:modified="modifiedUnsavedChangesState"
							:saving="savingUnsavedChanges"
							inline
							@reset="resetUnsavedChanges"
							@save="saveUnsavedChanges"
						/>
					</div>
				</section>
			</div>
		</div>
	</NewModal>
</template>

<style scoped lang="scss">
.solara-app-settings-shell {
	position: relative;
	display: flex;
	flex-direction: column;
	background: var(--color-bg);
	border-radius: 20px;
	overflow: hidden;
	height: min(42rem, calc(100vh - 5rem));
	box-shadow:
		0 24px 70px rgba(0, 0, 0, 0.78),
		0 0 0 1px color-mix(in srgb, var(--surface-5) 65%, transparent);
}

.light-mode .solara-app-settings-shell {
	box-shadow:
		0 24px 64px rgba(15, 23, 42, 0.18),
		0 0 0 1px var(--surface-5);
}

@media (prefers-reduced-motion: no-preference) {
	.solara-tab-indicator { animation: mark-tab 240ms ease-out; }
	.solara-app-settings-content > :first-child { animation: show-tab 180ms ease-out; }
	@keyframes mark-tab { from { transform: scaleY(.1); } }
	@keyframes show-tab { from { opacity: 0; translate: 6px 0; } }
}

.filter-tabs {
	width: 100%; font: inherit; font-size: .82rem; margin-bottom: .7rem;
	background: var(--color-bg); color: var(--color-contrast);
	padding: .55rem .7rem; border: 1px solid var(--surface-5); border-radius: .6rem;
}
.filter-tabs:focus-visible { outline: 2px solid var(--color-brand); }
.solara-app-settings-body {
	display: grid;
	grid-template-columns: 15rem minmax(0, 1fr);
	flex: 1;
	min-height: 0;
}

.solara-app-settings-sidebar {
	display: flex;
	flex-direction: column;
	background: color-mix(in srgb, var(--surface-2) 92%, var(--color-bg));
	border-right: 1px solid color-mix(in srgb, var(--surface-5) 55%, transparent);
	padding: 1rem 0.85rem;
	min-height: 0;
}

.solara-app-settings-brand-card {
	display: flex;
	align-items: center;
	gap: 0.7rem;
	padding: 0.65rem 0.75rem;
	border-bottom: 1px solid var(--surface-5);
	margin-bottom: 0.85rem;
}

.solara-brand-emblem {
	width: 36px;
	height: 36px;
	border-radius: 11px;
	background: color-mix(in srgb, var(--color-brand) 14%, transparent);
	display: flex;
	align-items: center;
	justify-content: center;
	flex-shrink: 0;
}

.solara-app-settings-nav {
	display: flex;
	flex-direction: column;
	gap: 0.45rem;
	overflow-y: auto;
	flex: 1;
	padding-right: 2px;
}

.solara-app-settings-tab {
	position: relative;
	display: flex;
	align-items: center;
	gap: 0.625rem;
	width: 100%;
	padding: 0.58rem 0.78rem;
	border: 0;
	border-radius: 11px;
	background: transparent;
	color: var(--color-secondary);
	font-size: 0.84rem;
	font-weight: 600;
	text-align: left;
	cursor: pointer;
	transition:
		background-color 140ms ease,
		color 140ms ease;

	&:hover {
		background: color-mix(in srgb, var(--color-contrast) 6%, transparent);
		color: var(--color-contrast);
	}

	&.is-active {
		background: color-mix(in srgb, var(--color-brand) 14%, transparent);
		color: var(--color-brand);
	}
}

.solara-tab-indicator {
	position: absolute;
	left: 0;
	top: 20%;
	bottom: 20%;
	width: 3px;
	border-radius: 999px;
	background: var(--color-brand);
	box-shadow: 0 0 10px color-mix(in srgb, var(--color-brand) 65%, transparent);
}

.solara-app-settings-footer {
	margin-top: auto;
	padding-top: 0.85rem;
	border-top: 1px solid color-mix(in srgb, var(--surface-5) 55%, transparent);
}

.solara-app-settings-stage {
	display: flex;
	flex-direction: column;
	min-height: 0;
	background: var(--color-bg);
	position: relative;
}

.solara-app-settings-header {
	display: flex;
	align-items: center;
	justify-content: space-between;
	gap: 1rem;
	padding: 1.15rem 1.5rem 0.95rem;
	border-bottom: 1px solid color-mix(in srgb, var(--surface-5) 55%, transparent);
	flex-shrink: 0;
}

.solara-close-btn {
	width: 34px;
	height: 34px;
	border-radius: 10px;
	border: 0;
	background: color-mix(in srgb, var(--color-contrast) 6%, transparent);
	color: var(--color-secondary);
	display: flex;
	align-items: center;
	justify-content: center;
	cursor: pointer;
	flex-shrink: 0;
	transition:
		background-color 140ms ease,
		color 140ms ease;

	&:hover {
		background: color-mix(in srgb, var(--color-contrast) 12%, transparent);
		color: var(--color-contrast);
	}
}

.solara-app-settings-content {
	flex: 1;
	min-height: 0;
	overflow-y: auto;
	padding: 1.25rem 1.5rem 1.75rem;
}

.solara-unsaved-dock {
	padding: 0.78rem 1.5rem;
	border-top: 1px solid color-mix(in srgb, var(--color-brand) 28%, var(--surface-5));
	background: color-mix(in srgb, var(--surface-2) 94%, var(--color-bg));
	flex-shrink: 0;
	animation: solara-dock-in 160ms ease-out;

	:deep(.floating-action-bar--inline) {
		filter: none;
	}

	:deep([role='toolbar']) {
		background: transparent;
		border: 0;
		border-radius: 0;
		box-shadow: none;
		padding: 0;
		gap: 0.75rem;
		min-height: 2.35rem;
	}

	:deep([role='toolbar'] > p) {
		display: inline-flex;
		align-items: center;
		gap: 0.55rem;
		font-size: 0.85rem;
		font-weight: 650;
		color: var(--color-contrast);
	}

	:deep([role='toolbar'] > p::before) {
		content: '';
		width: 0.45rem;
		height: 0.45rem;
		border-radius: 999px;
		background: var(--color-brand);
		flex-shrink: 0;
	}

	:deep([role='toolbar'] > div) {
		gap: 0.6rem;
		align-items: center;
	}

	:deep(.floating-action-bar-enter-from),
	:deep(.floating-action-bar-leave-to) {
		transform: translateY(6px);
		opacity: 0;
	}

	:deep(.floating-action-bar-enter-active),
	:deep(.floating-action-bar-leave-active) {
		transition:
			transform 160ms ease-out,
			opacity 160ms ease-out;
	}
}

@keyframes solara-dock-in {
	from {
		opacity: 0;
		transform: translateY(6px);
	}
}

@media (prefers-reduced-motion: reduce) {
	.solara-unsaved-dock {
		animation: none;
	}
}

@media (max-width: 720px) {
	.solara-app-settings-body {
		grid-template-columns: 1fr;
	}

	.solara-app-settings-sidebar {
		border-right: 0;
		border-bottom: 1px solid color-mix(in srgb, var(--surface-5) 55%, transparent);
	}
}
</style>
