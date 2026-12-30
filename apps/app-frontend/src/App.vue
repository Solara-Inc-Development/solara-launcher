<script setup>
import { ModrinthApiError } from '@modrinth/api-client'
import {
	ArrowBigUpDashIcon,
	ArrowLeftRightIcon,
	LogInIcon,
	LogOutIcon,
	PlayIcon,
	PlusIcon,
	RefreshCwIcon,
	ServerStackIcon,
	SettingsIcon,
	SpinnerIcon,
	ToggleRightIcon,
	UserIcon,
	UserPlusIcon,
	XIcon,
} from '@modrinth/assets'
import {
	AccountSwitchOverlay,
	commonMessages,
	commonSettingsMessages,
	ContentInstallModal,
	ContentUpdaterModal,
	CreationFlowModal,
	defineMessages,
	I18nDebugPanel,
	NotificationPanel,
	PopupNotificationPanel,
	provideFileDownload,
	provideIconCache as provideLegacyIconCache,
	provideLoadingState as provideLegacyLoadingState,
	provideModalBehavior,
	provideModrinthClient,
	provideNotificationManager as provideLegacyNotificationManager,
	providePageContext,
	providePopupNotificationManager,
	TooltipDirective,
	useVIntl,
} from '@modrinth/ui'
import {
	Admonition,
	LoadingBar,
	provideIconCache,
	provideLoadingState,
	provideNotificationManager,
	useFormatBytes,
} from '@/solara-ui'
import { renderString } from '@modrinth/utils/parse'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { getVersion } from '@tauri-apps/api/app'
import { convertFileSrc, invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { fetch as tauriFetch } from '@tauri-apps/plugin-http'
import { openUrl } from '@tauri-apps/plugin-opener'
import { arch, platform, type } from '@tauri-apps/plugin-os'
import { saveWindowState, StateFlags } from '@tauri-apps/plugin-window-state'
import { useMediaQuery } from '@vueuse/core'
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { RouterView, useRoute, useRouter } from 'vue-router'

import { createRunningGames, provideRunningGames } from '@/app/runtime/running-games'
import { useRouteLoading } from '@/app/runtime/use-route-loading'
import AppTitleBar from '@/app/shell/title-bar/index.vue'
import { trackExternalFileDownload } from '@/components/ui/download-manager/external-file-downloads'
import ErrorModal from '@/components/ui/ErrorModal.vue'
import AddServerToInstanceModal from '@/components/ui/install_flow/AddServerToInstanceModal.vue'
import UnknownPackWarningModal from '@/components/ui/install_flow/UnknownPackWarningModal.vue'
import IconEditorModal from '@/components/ui/instance_settings/InstanceIconEditorModal.vue'
import SolaraRustOption from '@/features/instances/solara-rust-option.vue'
import MinecraftAuthErrorModal from '@/components/ui/minecraft-auth-error-modal/MinecraftAuthErrorModal.vue'
import MinecraftRequiredModal from '@/components/ui/minecraft-required-modal/MinecraftRequiredModal.vue'
import InstallToPlayModal from '@/components/ui/modal/InstallToPlayModal.vue'
import ModpackAlreadyInstalledModal from '@/components/ui/modal/ModpackAlreadyInstalledModal.vue'
import CatalogFeatureUnavailableModal from '@/components/ui/modal/CatalogFeatureUnavailableModal.vue'
import UpdateToPlayModal from '@/components/ui/modal/UpdateToPlayModal.vue'
import PixelGlyph from '@/components/ui/PixelGlyph.vue'
import NavButton from '@/components/ui/NavButton.vue'
import QuickInstanceSwitcher from '@/components/ui/QuickInstanceSwitcher.vue'
import SplashScreen from '@/components/ui/SplashScreen.vue'
import { useCheckDisableMouseover } from '@/composables/macCssFix.js'
import { useAppEvent } from '@/composables/use-app-event'
import { useAppSettings } from '@/composables/use-app-settings.ts'
import { useAuthServerReachability } from '@/composables/use-auth-server-reachability'
import { useError } from '@/composables/use-error.js'
import { useInstanceMetadataRefresh } from '@/composables/use-instance-metadata-refresh'
import { useQuickInstanceLimit } from '@/composables/use-quick-instance-limit.ts'
import { isDarkTheme, useTheme } from '@/composables/use-theme.ts'
import { config } from '@/config'
import InstanceActionModals from '@/features/instances/instance-actions/instance-action-modals.vue'
import {
	createInstanceLaunchState,
	provideInstanceLaunchState,
} from '@/features/instances/launch-state'
import { provideMinecraftAccounts } from '@/features/minecraft-accounts/context'
import { useMinecraftAccounts } from '@/features/minecraft-accounts/use-minecraft-accounts'
import AppSettingsModal from '@/features/settings/app-settings-modal/index.vue'
import { provideSettingsActions } from '@/features/settings/settings-actions'
import NewUpdateModal from '@/features/updates/new-update-modal/index.vue'
import { getAccountAppearance, rememberAccountAppearance } from '@/helpers/account-appearance.ts'
import {
	hide_ads_window,
	init_ads_window,
	perform_ads_consent_action,
	release_ads_window_hold,
	should_show_ads_consent_popup,
	take_ads_window_hold,
} from '@/helpers/ads.js'
import { debugAnalytics, initAnalytics, trackEvent } from '@/helpers/analytics'
import { check_reachable } from '@/helpers/auth.js'
import { get_user, get_user_many, get_version } from '@/helpers/cache.js'
import { install_create_modpack_instance, install_get_modpack_preview } from '@/helpers/install'
import {
	can_current_user_use_shared_instances,
	get as getInstance,
	run,
	set_global_synced_option,
} from '@/helpers/instance'
import {
	get as getCreds,
	getAll as getAllCreds,
	login,
	logout,
	removeUser,
	setActive,
} from '@/helpers/mr_auth.ts'
import { mergeUrlQuery, parseModrinthLink } from '@/helpers/project-links.ts'
import {
	appSettingsKeys,
	get as getSettings,
	set as setSettings,
} from '@/helpers/settings.ts'
import { debugStartup, traceStartupStep } from '@/helpers/startup-debug'
import { get_opening_command, initialize_state } from '@/helpers/state'
import {
	globalSyncedOptionsQueryOptions,
	syncedOptionsKeys,
} from '@/helpers/synced-options'
import { hasActivePride26Midas, hasMidasBadge } from '@/helpers/user-campaigns.ts'
import { get_user_preferences } from '@/helpers/user-preferences.ts'
import { parse_modrinth_user_link } from '@/helpers/users'
import {
	areUpdatesEnabled,
	enqueueUpdateForInstallation,
	getOS,
	getUpdateSize,
	isDev,
	isNetworkMetered,
	setRestartAfterPendingUpdate,
} from '@/helpers/utils.js'
import { start_join_server, start_join_singleplayer_world } from '@/helpers/worlds.ts'
import i18n, { setLocale } from '@/i18n.config'
import { screenshotKeys } from '@/pages/instance/query-options'
import { createFileDownload } from '@/platform/adapters/file-download'
import { createIconCache } from '@/platform/adapters/icon-cache'
import { createAppClient } from '@/platform/modrinth-client'
import {
	appUpdateState,
	downloadAvailableAppUpdate,
	getNextAppUpdatePopupTime,
	installAvailableAppUpdate,
	markAppUpdateActionable,
	markAppUpdatePopupShown,
	openAppUpdateChangelog,
	setAppUpdateActions,
} from '@/providers/app-update.ts'
import { createContentInstall, provideContentInstall } from '@/providers/content-install'
import {
	provideAppUpdateDownloadProgress,
	subscribeToDownloadProgress,
} from '@/providers/download-progress.ts'
import { createServerInstall, provideServerInstall } from '@/providers/server-install'
import { setupProviders } from '@/providers/setup'
import { setupAppEventsProvider } from '@/providers/setup/app-events'
import { setupAuthProvider } from '@/providers/setup/auth'
import { setupAppUserPreferencesProvider } from '@/providers/setup/user-preferences.ts'
import { createBreadcrumbManager, provideBreadcrumbManager } from '@/shared/breadcrumbs'
import { appMessages } from '@/utils/app-messages'
import { AppNotificationManager } from './providers/app-notifications'
import { AppPopupNotificationManager } from './providers/app-popup-notifications'

debugStartup('App setup entered')
const appSettings = useAppSettings()
const appTheme = useTheme()
const quickInstances = useQuickInstanceLimit()
const compactNav = useMediaQuery('(max-width: 1149px)')
const router = useRouter()
const route = useRoute()
const { channel: appEventChannel, events: appEvents } = setupAppEventsProvider()
useInstanceMetadataRefresh(appEvents)
const showSolaraRust =
	import.meta.env.VITE_SOLARA_RELEASE_CHANNEL === 'alpha' &&
	platform() === 'windows' &&
	arch() === 'x86_64'
const breadcrumbManager = createBreadcrumbManager()
provideBreadcrumbManager(breadcrumbManager)
let fullscreenAdsWindowHold = false

async function handleFullscreenChange() {
	const fullscreen = document.fullscreenElement !== null
	if (fullscreen === fullscreenAdsWindowHold) return

	fullscreenAdsWindowHold = fullscreen
	try {
		if (fullscreen) {
			await take_ads_window_hold()
		} else {
			await release_ads_window_hold()
		}
	} catch (error) {
		fullscreenAdsWindowHold = !fullscreen
		handleError(error)
	}
}

const credentials = ref(null)
const storedModrinthAccounts = ref([])
let credentialsRefreshId = 0
const notificationManager = new AppNotificationManager()
provideNotificationManager(notificationManager)
provideLegacyNotificationManager(notificationManager) // temporary bridge for remaining packages/ui components
const { handleError, addNotification } = notificationManager

useAppEvent(
	'warning',
	(event) =>
		addNotification({
			title: formatMessage(messages.warning),
			text: event.message,
			type: 'warning',
		}),
	appEvents,
)

const popupNotificationManager = new AppPopupNotificationManager()
providePopupNotificationManager(popupNotificationManager)
const { addPopupNotification } = popupNotificationManager
let adsConsentPopupId = null

const tauriApiClient = createAppClient()
provideModrinthClient(tauriApiClient)
provideFileDownload(createFileDownload(tauriApiClient, trackExternalFileDownload))
const iconCache = createIconCache()
provideIconCache(iconCache)
provideLegacyIconCache(iconCache) // temporary bridge for remaining packages/ui components
provideInstanceLaunchState(createInstanceLaunchState())
const hasPlus = computed(() => true)
const showAd = computed(() => false)
const adConsentAvailable = computed(() => false)
providePageContext({
	hierarchicalSidebarAvailable: ref(true),
	showAds: showAd,
	adConsentAvailable,
	floatingActionBarOffsets: {
		left: ref('var(--left-bar-width)'),
		right: ref('0.5rem'),
	},
	featureFlags: {
		serverRamAsBytesAlwaysOn: computed(() =>
			appSettings.getFeatureFlag('server_ram_as_bytes_always_on'),
		),
	},
	openExternalUrl: (url) => void openUrl(url),
})
provideModalBehavior({
	noblur: computed(() => !appTheme.advancedRendering),
})

const creationIconEditorModal = ref(null)
const creationGeneratedIcon = ref(null)
const creationIconTarget = ref('creation-flow')

const {
	installationModal,
	unknownPackWarningModal,
	fetchExistingInstanceNames,
	handleCreate,
	handleBrowseModpacks,
	searchProjects,
	getLoaderManifest,
	setModpackAlreadyInstalledModal,
	handleModpackDuplicateCreateAnyway,
	handleModpackDuplicateGoToInstance,
	onboardingChecklist,
	tags,
} = setupProviders(
	tauriApiClient,
	notificationManager,
	popupNotificationManager,
	appEvents,
	(iconPath) =>
		creationGeneratedIcon.value?.path === iconPath ? creationGeneratedIcon.value.config : null,
)

async function randomizeCreationIcon() {
	const generated = await creationIconEditorModal.value?.randomizeAndSave()
	if (!generated) return null

	creationGeneratedIcon.value = { path: generated.iconPath, config: generated.config }
	return {
		path: generated.iconPath,
		previewUrl: convertFileSrc(generated.iconPath),
	}
}

function customizeCreationIcon() {
	creationIconTarget.value = 'creation-flow'
	creationIconEditorModal.value?.show()
}

function customizeContentInstallIcon() {
	creationIconTarget.value = 'content-install'
	creationIconEditorModal.value?.show()
}

function onCreationIconSaved(iconPath, config) {
	creationGeneratedIcon.value = { path: iconPath, config }
	if (creationIconTarget.value === 'content-install') {
		modInstallModal.value?.setIcon(iconPath, convertFileSrc(iconPath))
		return
	}

	const context = installationModal.value?.ctx
	if (!context) return

	context.instanceIcon.value = null
	context.instanceIconUrl.value = convertFileSrc(iconPath)
	context.instanceIconPath.value = iconPath
}

const displayedServerInviteNotifications = new Set()
const serverInvitePopupNotificationIds = new Set()
let liveNotificationGeneration = 0
let liveNotificationsEnabled = true

const offline = ref(!navigator.onLine)
window.addEventListener('offline', () => {
	offline.value = true
})
window.addEventListener('online', () => {
	offline.value = false
})

const os = ref('')
const isDevEnvironment = ref(false)

const stateInitialized = ref(false)
const runningGames = createRunningGames(appEvents, handleError)
provideRunningGames(runningGames)
const criticalErrorMessage = ref()

let unlistenResize
const isFullscreen = ref(false)

watch([os, isFullscreen], ([osName, fullscreen]) => {
	document.documentElement.classList.toggle('mac-traffic-lights', osName === 'MacOS' && !fullscreen)
})

const {
	isUnreachable: authUnreachable,
	isChecking: authReachabilityChecking,
	recheck: recheckAuthReachability,
} = useAuthServerReachability({ listenToWindowEvents: true })

let unlistenEditMenu

function handleEditMenuAction(action) {
	const event = new CustomEvent(`edit-menu:${action}`, { cancelable: true })
	if (document.dispatchEvent(event)) document.execCommand(action)
}

onMounted(async () => {
	try {
		const listeners = await Promise.all([
			listen('edit-menu://undo', () => handleEditMenuAction('undo')),
			listen('edit-menu://redo', () => handleEditMenuAction('redo')),
		])
		unlistenEditMenu = () => listeners.forEach((unlisten) => unlisten())
	} catch (error) {
		handleError(error)
	}

	await useCheckDisableMouseover()
	try {
		handleAdsConsentRequired(await should_show_ads_consent_popup())
	} catch (error) {
		handleError(error)
	}

	document.querySelector('body').addEventListener('click', handleClick)
	document.querySelector('body').addEventListener('auxclick', handleAuxClick)
	document.querySelector('body').addEventListener('contextmenu', handleContextMenu)
	document.addEventListener('fullscreenchange', handleFullscreenChange)
})

onUnmounted(async () => {
	document.querySelector('body').removeEventListener('click', handleClick)
	document.querySelector('body').removeEventListener('auxclick', handleAuxClick)
	document.querySelector('body').removeEventListener('contextmenu', handleContextMenu)
	document.removeEventListener('fullscreenchange', handleFullscreenChange)
	unlistenEditMenu?.()
	unlistenResize?.()
	clearDelayedUpdatePopup()

	if (fullscreenAdsWindowHold) {
		fullscreenAdsWindowHold = false
		await release_ads_window_hold().catch(handleError)
	}
	await unlistenUpdateDownload?.()
})

const { formatMessage } = useVIntl()
const formatBytes = useFormatBytes()

const messages = defineMessages({
	warning: { id: 'app.notification.warning', defaultMessage: 'Warning' },
	updateDownloadMissingVersion: {
		id: 'app.update.download-error.missing-version',
		defaultMessage: 'Failed to download update: no version available',
	},
	updateInstalledToastTitle: {
		id: 'app.update.complete-toast.title',
		defaultMessage: 'Version {version} was successfully installed!',
	},
	updateInstalledToastText: {
		id: 'app.update.complete-toast.text',
		defaultMessage: 'Click here to view the changelog.',
	},
	authUnreachableHeader: {
		id: 'app.auth-servers.unreachable.header',
		defaultMessage: 'Cannot reach authentication servers',
	},
	authUnreachableBody: {
		id: 'app.auth-servers.unreachable.body',
		defaultMessage:
			'Minecraft authentication servers may be down right now. Check your internet connection and try again later.',
	},
	adsConsentTitle: {
		id: 'app.ads-consent.title',
		defaultMessage: 'Your privacy and how ads support Catalog',
	},
	adsConsentBody: {
		id: 'app.ads-consent.body',
		defaultMessage:
			'Ads make Catalog possible and fund creator payouts. Our partners may store or access cookies in the app to personalize ads and measure performance.',
	},
	adsConsentManage: {
		id: 'app.ads-consent.manage',
		defaultMessage: 'Manage preferences',
	},
	adsConsentReject: {
		id: 'app.ads-consent.reject',
		defaultMessage: 'Reject all',
	},
	adsConsentAccept: {
		id: 'app.ads-consent.accept',
		defaultMessage: 'Accept all',
	},
	home: {
		id: 'app.nav.home',
		defaultMessage: 'Home',
	},
	modrinthHosting: {
		id: 'app.nav.modrinth-hosting',
		defaultMessage: 'Catalog Hosting',
	},
	screenshots: {
		id: 'app.nav.screenshots',
		defaultMessage: 'Screenshots',
	},
	createNewInstance: {
		id: 'app.nav.create-new-instance',
		defaultMessage: 'Create new instance',
	},
	modrinthAccount: {
		id: 'app.nav.modrinth-account',
		defaultMessage: 'catalog account',
	},
	viewProfile: {
		id: 'app.nav.view-profile',
		defaultMessage: 'View profile',
	},
	addFriend: {
		id: 'friends.action.add-friend',
		defaultMessage: 'Add a friend',
	},
	signInToModrinthAccount: {
		id: 'app.nav.sign-in-to-modrinth-account',
		defaultMessage: 'Sign into the catalog',
	},
	loadingProfile: {
		id: 'app.nav.loading-profile',
		defaultMessage: 'Loading profile...',
	},
	switchAccount: {
		id: 'app.nav.switch-account',
		defaultMessage: 'Switch account',
	},
	addAccount: {
		id: 'app.nav.add-account',
		defaultMessage: 'Add account',
	},
	removeAccount: {
		id: 'app.nav.remove-account',
		defaultMessage: 'Remove account',
	},
	restarting: {
		id: 'app.restarting',
		defaultMessage: 'Restarting...',
	},
	upgradeToModrinthPlus: {
		id: 'app.nav.upgrade-to-modrinth-plus',
		defaultMessage: 'Upgrade to Catalog supporter',
	},
})

function handleAdsConsentRequired(required) {
	if (!required) {
		if (adsConsentPopupId !== null) {
			popupNotificationManager.removeNotification(adsConsentPopupId)
			adsConsentPopupId = null
		}
		return
	}

	if (
		adsConsentPopupId !== null &&
		popupNotificationManager.getNotifications().some((item) => item.id === adsConsentPopupId)
	) {
		return
	}

	const notification = addPopupNotification({
		contentType: 'standard',
		title: formatMessage(messages.adsConsentTitle),
		text: formatMessage(messages.adsConsentBody),
		type: 'info',
		hideIcon: true,
		autoCloseMs: null,
		dismissible: false,
		buttons: [
			{
				label: formatMessage(messages.adsConsentManage),
				action: () => perform_ads_consent_action('manage').catch(handleError),
				color: 'standard',
				keepOpen: true,
			},
			{
				label: formatMessage(messages.adsConsentReject),
				action: () => perform_ads_consent_action('reject').catch(handleError),
				color: 'brand',
				keepOpen: true,
			},
			{
				label: formatMessage(messages.adsConsentAccept),
				action: () => perform_ads_consent_action('accept').catch(handleError),
				color: 'brand',
				keepOpen: true,
			},
		],
	})

	adsConsentPopupId = notification.id
}

async function setupApp() {
	tags.initialize()
	const [settings, platform, dev, version, fullscreen] = await Promise.all([
		traceStartupStep('Read startup settings', getSettings),
		traceStartupStep('Read operating system', getOS),
		traceStartupStep('Read development mode', isDev),
		traceStartupStep('Read app version', getVersion),
		type() === 'macos' ? getCurrentWindow().isFullscreen() : false,
		traceStartupStep('Initialize onboarding checklist', () => onboardingChecklist.initialize()),
	])
	queryClient.setQueryData(appSettingsKeys.all, settings)

	const {
		theme,
		locale,
		telemetry,
		sync_theme_across_devices,
		sync_behavior_across_devices,
		sync_features_across_devices,
		always_show_copy_details,
		hide_installed_modpacks,
		advanced_filters_collapsed,
		dismissed_photosensitivity_filter_warning,
		friends_active_collapsed,
		friends_online_collapsed,
		friends_offline_collapsed,
		friends_pending_collapsed,
		developer_mode,
		feature_flags,
		pending_update_toast_for_version,
	} = settings

	// Initialize locale from saved settings
	if (locale) {
		await traceStartupStep('Apply startup locale', () => setLocale(locale))
	}

	Object.assign(appSettings.featureFlags, feature_flags)
	isFullscreen.value = fullscreen
	os.value = platform
	isDevEnvironment.value = dev
	appSettings.nativeDecorations = false
	if (os.value !== 'MacOS') {
		await traceStartupStep('Apply window decorations', () =>
			getCurrentWindow().setDecorations(false),
		)
	}

	appTheme.preferred = theme === 'light' ? 'light' : 'oled'
	appTheme.advancedRendering = false
	appTheme.syncAcrossDevices = sync_theme_across_devices
	appSettings.syncBehaviorAcrossDevices = sync_behavior_across_devices
	appSettings.syncFeaturesAcrossDevices = sync_features_across_devices
	appSettings.hideNametagSkinsPage = false
	appSettings.toggleSidebar = false
	appSettings.showFilesTabInInstances = false
	appSettings.showWorldsTabInInstances = false
	appSettings.showScreenshotsTabInInstances = true
	appSettings.showSkinSelectorInSidebar = true
	appSettings.refocusOnGameClose = false
	appSettings.compactInstanceCards = false
	appSettings.showPlayTime = false
	appSettings.warnOnUnknownModpacks = false
	appSettings.skipNonEssentialWarnings = false
	appSettings.showJumpIn = false
	appSettings.alwaysShowCopyDetails = always_show_copy_details
	appSettings.hideInstalledModpacks = hide_installed_modpacks
	appSettings.advancedFiltersCollapsed = advanced_filters_collapsed
	appSettings.dismissedPhotosensitivityFilterWarning = dismissed_photosensitivity_filter_warning
	appSettings.friendsActiveCollapsed = friends_active_collapsed
	appSettings.friendsOnlineCollapsed = friends_online_collapsed
	appSettings.friendsOfflineCollapsed = friends_offline_collapsed
	appSettings.friendsPendingCollapsed = friends_pending_collapsed
	appSettings.devMode = developer_mode
	stateInitialized.value = true
	void runningGames.refresh()
	debugStartup('App state initialized')
	await traceStartupStep('Render initialized app', nextTick)
	await newUpdateModal.value?.notifyForVersion(version, pending_update_toast_for_version)

	if (platform === 'MacOS') {
		unlistenResize = await getCurrentWindow().onResized(async () => {
			isFullscreen.value = await getCurrentWindow().isFullscreen()
		})
	}

	if (telemetry) {
		initAnalytics()
		if (dev) debugAnalytics()
		trackEvent('Launched', { version, dev })
	}

	const osType = await traceStartupStep('Read operating system type', async () => type())
	if (osType === 'macos') {
		document.getElementsByTagName('html')[0].classList.add('mac')
	} else {
		document.getElementsByTagName('html')[0].classList.add('windows')
	}

	traceStartupStep('Read opening command', get_opening_command).then(handleCommand)
	traceStartupStep('Refresh startup credentials', fetchCredentials)

	if (pending_update_toast_for_version !== null) {
		const settings = await traceStartupStep(
			'Read settings to clear update notification',
			getSettings,
		)
		settings.pending_update_toast_for_version = null
		await traceStartupStep('Clear update notification', () => setSettings(settings))
	}
}

const stateFailed = ref(false)
const {
	loading,
	canNavigateBack,
	canNavigateForward,
	onboardingPageReady,
	onSuspensePending,
	onSuspenseResolve,
} = useRouteLoading({ stateInitialized, stateFailed })
// Shared-instance lock polling removed in Phase 2 (local-only runtime).
provideLoadingState(loading)
provideLegacyLoadingState(loading) // temporary bridge for remaining packages/ui components

traceStartupStep('Initialize backend state', () => initialize_state(appEventChannel))
	.then(() => {
		traceStartupStep('Initialize frontend state', setupApp).catch((err) => {
			stateFailed.value = true
			console.error(err)
			error.showError(err, null, false, 'state_init')
		})
	})
	.catch((err) => {
		stateFailed.value = true
		console.error('Failed to initialize app', err)
		error.showError(err, null, false, 'state_init')
	})

const handleClose = async () => {
	await saveWindowState(StateFlags.ALL)
	await getCurrentWindow().close()
}

const queryClient = useQueryClient()

const error = useError()
const errorModal = ref()
const minecraftAuthErrorModal = ref()
const minecraftRequiredModal = ref()

const contentInstall = createContentInstall({ router, handleError, appEvents })
provideContentInstall(contentInstall)
const {
	instances: contentInstallInstances,
	compatibleLoaders: contentInstallLoaders,
	gameVersions: contentInstallGameVersions,
	loading: contentInstallLoading,
	defaultTab: contentInstallDefaultTab,
	preferredLoader: contentInstallPreferredLoader,
	preferredGameVersion: contentInstallPreferredGameVersion,
	releaseGameVersions: contentInstallReleaseGameVersions,
	projectInfo: contentInstallProjectInfo,
	handleInstallToInstance,
	handleCreateAndInstall,
	prepareNewInstance,
	handleNavigate: handleContentInstallNavigate,
	handleCancel: handleContentInstallCancel,
	setContentInstallModal,
	setModpackAlreadyInstalledModal: setContentInstallModpackAlreadyInstalledModal,
	handleModpackDuplicateCreateAnyway: handleContentInstallModpackDuplicateCreateAnyway,
	handleModpackDuplicateGoToInstance: handleContentInstallModpackDuplicateGoToInstance,
	setIncompatibilityWarningModal: setContentIncompatibilityWarningModal,
	incompatibilityWarningVersions: contentInstallIncompatibilityWarningVersions,
	incompatibilityWarningCurrentGameVersion: contentInstallIncompatibilityWarningCurrentGameVersion,
	incompatibilityWarningCurrentLoader: contentInstallIncompatibilityWarningCurrentLoader,
	incompatibilityWarningProjectType: contentInstallIncompatibilityWarningProjectType,
	incompatibilityWarningProjectIconUrl: contentInstallIncompatibilityWarningProjectIconUrl,
	incompatibilityWarningProjectName: contentInstallIncompatibilityWarningProjectName,
	incompatibilityWarningMessage: contentInstallIncompatibilityWarningMessage,
	incompatibilityWarningInstalling: contentInstallIncompatibilityWarningInstalling,
	handleIncompatibilityWarningInstall: handleContentInstallIncompatibilityWarningInstall,
	handleIncompatibilityWarningCancel: handleContentInstallIncompatibilityWarningCancel,
} = contentInstall

async function prepareCreationProjectInstall(projectId, projectType) {
	if (projectType === 'modpack') {
		await contentInstall.install(
			projectId,
			null,
			null,
			'CreationModalProject',
			undefined,
			(instanceId) => void router.push(`/instance/${encodeURIComponent(instanceId)}`),
		)
		return null
	}

	await prepareNewInstance(projectId)
	const info = contentInstallProjectInfo.value
	if (!info) throw new Error(`Project information is unavailable: '${projectId}'`)

	return {
		projectId,
		title: info.title,
		iconUrl: info.iconUrl,
		link: info.link,
		owner: info.owner,
		compatibleLoaders: [...contentInstallLoaders.value],
		gameVersions: [...contentInstallGameVersions.value],
		releaseGameVersions: new Set(contentInstallReleaseGameVersions.value),
	}
}

const serverInstall = createServerInstall({
	router,
	handleError,
	popupNotificationManager,
	appEvents,
})
provideServerInstall(serverInstall)
const {
	setInstallToPlayModal: setServerInstallToPlayModal,
	setUpdateToPlayModal: setServerUpdateToPlayModal,
	setAddServerToInstanceModal: setServerAddServerToInstanceModal,
	playServerProject,
} = serverInstall

const modInstallModal = ref()
const modpackAlreadyInstalledModal = ref()
const contentInstallModpackAlreadyInstalledModal = ref()
const addServerToInstanceModal = ref()
const incompatibilityWarningModal = ref()
const installToPlayModal = ref()
const updateToPlayModal = ref()

const catalogUnavailableModal = ref()
const appSettingsModal = ref()
const newUpdateModal = ref()

const settingsActions = provideSettingsActions({
	openSettings: () => appSettingsModal.value?.show(),
	openProfile: () => appSettingsModal.value?.showProfile(),
	openFeatureFlags: () => appSettingsModal.value?.showFeatureFlags(),
	openSyncedOptions: () => appSettingsModal.value?.showSyncedOptions(),
	openInstanceDefaults: (tab) => appSettingsModal.value?.showInstanceDefaults(tab),
})

watch(incompatibilityWarningModal, (modal) => {
	if (modal) {
		setContentIncompatibilityWarningModal(modal)
	}
})

const authProvider = setupAuthProvider(credentials, async () => {
	await catalogUnavailableModal.value?.show()
})

const userPreferences = setupAppUserPreferencesProvider(authProvider, notificationManager)
let userPreferencesSync = Promise.resolve()

watch(
	[userPreferences.preferences, stateInitialized],
	([preferences, initialized]) => {
		if (!preferences || !initialized) return

		userPreferencesSync = userPreferencesSync
			.then(async () => {
				const settings = await getSettings()
				const selectedTheme = preferences.appearance.auto ? 'system' : preferences.appearance.theme
				const userId = credentials.value?.user_id ?? credentials.value?.user?.id
				if (userId) {
					rememberAccountAppearance(userId, preferences.appearance)
				}
				if (appTheme.syncAcrossDevices && isDarkTheme(preferences.appearance.theme)) {
					appTheme.preferredDark = preferences.appearance.theme
				}
				const locale = preferences.localization.locale
				const behavior = preferences.behavior
				let settingsChanged = false

				if (appTheme.syncAcrossDevices && appTheme.preferred !== selectedTheme) {
					appTheme.preferred = selectedTheme
				}
				if (i18n.global.locale.value !== locale) {
					await setLocale(locale)
				}

				if (appTheme.syncAcrossDevices && settings.theme !== selectedTheme) {
					settings.theme = selectedTheme
					settingsChanged = true
				}
				if (settings.locale !== locale) {
					settings.locale = locale
					settingsChanged = true
				}

				if (behavior && appSettings.syncBehaviorAcrossDevices) {
					appSettings.refocusOnGameClose = false
					appSettings.compactInstanceCards = false
					appSettings.showPlayTime = false
					appSettings.warnOnUnknownModpacks = false
					appSettings.skipNonEssentialWarnings = false
					appSettings.toggleSidebar = false
					appSettings.hideNametagSkinsPage = false

					const lockedFalseKeys = [
						'hide_on_process_start',
						'refocus_on_game_close',
						'toggle_sidebar',
						'compact_instance_cards',
						'show_play_time',
						'hide_nametag_skins_page',
						'warn_on_unknown_modpacks',
						'skip_non_essential_warnings',
					]
					for (const key of lockedFalseKeys) {
						if (settings[key] !== false) {
							settings[key] = false
							settingsChanged = true
						}
					}
				}

				if (behavior && appSettings.syncFeaturesAcrossDevices) {
					appSettings.showFilesTabInInstances = false
					appSettings.showWorldsTabInInstances = false
					appSettings.showScreenshotsTabInInstances = true
					appSettings.showSkinSelectorInSidebar = true
					appSettings.showJumpIn = false
					quickInstances.setLimit(null)

					const showAllScreenshots = behavior.show_all_screenshots
					if (typeof showAllScreenshots === 'boolean') {
						const globalSyncedOptions =
							await queryClient.fetchQuery(globalSyncedOptionsQueryOptions())
						if (globalSyncedOptions.screenshots !== showAllScreenshots) {
							const updatedGlobalSyncedOptions = await set_global_synced_option(
								'screenshots',
								showAllScreenshots,
							)
							queryClient.setQueryData(syncedOptionsKeys.global, updatedGlobalSyncedOptions)
							await queryClient.invalidateQueries({ queryKey: screenshotKeys.all })
						}
					}
				}

				if (settingsChanged) {
					await setSettings(settings)
					queryClient.setQueryData(appSettingsKeys.all, settings)
				}
			})
			.catch(handleError)
	},
	{ immediate: true },
)

async function validateSession(sessionToken) {
	try {
		const response = await tauriFetch(`${config.labrinthBaseUrl}/v2/user`, {
			method: 'GET',
			headers: { Authorization: sessionToken },
		})
		if (response.status === 401) return false
		return true
	} catch {
		return true
	}
}

async function fetchCredentials() {
	const hadSession = !!credentials.value?.session
	const refreshId = ++credentialsRefreshId
	credentials.value = undefined

	const creds = await traceStartupStep('Read stored credentials', getCreds).catch(handleError)
	if (refreshId !== credentialsRefreshId) return
	if (!creds && hadSession) clearLiveNotifications()

	if (creds && creds.user_id) {
		if (
			creds.session &&
			!(await traceStartupStep('Validate stored session', () => validateSession(creds.session)))
		) {
			if (refreshId !== credentialsRefreshId) return

			clearLiveNotifications()
			await removeUser(creds.user_id).catch(handleError)
			if (refreshId !== credentialsRefreshId) return

			credentials.value = null
			liveNotificationsEnabled = false
			await fetchStoredModrinthAccounts()
			return
		}
		creds.user = await traceStartupStep('Fetch signed-in user', () =>
			get_user(creds.user_id, 'bypass'),
		).catch(handleError)
		if (refreshId !== credentialsRefreshId) return
	}
	credentials.value = creds ?? null
	liveNotificationsEnabled = !!creds?.session
	await traceStartupStep('Load stored account profiles', fetchStoredModrinthAccounts)
}

async function requestSignIn() {
	await catalogUnavailableModal.value?.show()
}

async function logOut() {
	if (!credentials.value?.user) return
	await completeAccountSwitch(() => logout())
}

async function fetchStoredModrinthAccounts() {
	const all = (await getAllCreds().catch(handleError)) ?? []
	const ids = all.map((account) => account.user_id)
	const users = ids.length ? ((await get_user_many(ids).catch(handleError)) ?? []) : []
	const usersById = new Map(users.map((user) => [user.id, user]))

	storedModrinthAccounts.value = all.map((account) => ({
		...account,
		user: usersById.get(account.user_id) ?? {
			id: account.user_id,
			username: account.user_id,
			avatar_url: null,
			role: 'developer',
		},
	}))
}

const accountSwitcherAccounts = computed(() => {
	const currentId = credentials.value?.session ? credentials.value.user_id : null

	return storedModrinthAccounts.value.map((account) => ({
		...account,
		optionId: `account-${account.user_id}`,
		current: account.user_id === currentId,
	}))
})

const profileButtonTooltip = computed(() => {
	if (credentials.value === undefined) return formatMessage(messages.loadingProfile)
	if (credentials.value?.user) return formatMessage(messages.modrinthAccount)
	return formatMessage(messages.signInToModrinthAccount)
})

const accountSwitcherOptions = computed(() => [
	...accountSwitcherAccounts.value.map((account) => ({
		id: account.optionId,
		label: account.user.username,
		selected: account.current,
		action: () => switchModrinthAccount(account),
		trailingAction: {
			label: formatMessage(messages.removeAccount),
			icon: XIcon,
			color: 'red',
			action: () => forgetModrinthAccount(account.user_id),
		},
	})),
	{
		type: 'divider',
	},
	{
		id: 'add-account',
		label: formatMessage(messages.addAccount),
		icon: PlusIcon,
		action: () => requestSignIn(),
	},
])

const isSwitchingAccount = ref(false)

async function persistAppearanceTheme(appearance) {
	const selectedTheme = appearance.auto ? 'system' : appearance.theme
	appTheme.applyAccountAppearance(appearance)
	const settings = await getSettings()
	if (settings.theme !== selectedTheme) {
		settings.theme = selectedTheme
		await setSettings(settings)
	}
}

async function completeAccountSwitch(task) {
	isSwitchingAccount.value = true
	await nextTick()
	try {
		await task()
		window.location.reload()
	} catch (error) {
		isSwitchingAccount.value = false
		handleError(error)
	}
}

async function switchModrinthAccount(account) {
	if (account.current) return

	const cached = getAccountAppearance(account.user_id)
	if (cached) await persistAppearanceTheme(cached)
	await nextTick()

	await completeAccountSwitch(async () => {
		await setActive(account.user_id)
		if (cached) return

		try {
			const preferences = await get_user_preferences(account.user_id)
			rememberAccountAppearance(account.user_id, preferences.appearance)
			await persistAppearanceTheme(preferences.appearance)
			await nextTick()
		} catch {
			// no saved appearance for this account
		}
	})
}

async function forgetModrinthAccount(userId) {
	const isCurrent = credentials.value?.user_id === userId && !!credentials.value?.session
	if (isCurrent) {
		await completeAccountSwitch(() => removeUser(userId))
		return
	}

	await removeUser(userId).catch(handleError)
	await fetchStoredModrinthAccounts()
}

const modrinthAccountMenuOptions = computed(() => [
	{
		id: 'view-profile',
		label: formatMessage(messages.viewProfile),
		icon: UserIcon,
		action: () => router.push(`/user/${encodeURIComponent(credentials.value.user.username)}`),
	},
	{
		id: 'flags',
		label: formatMessage(commonSettingsMessages.featureFlags),
		icon: ToggleRightIcon,
		shown: appSettings.devMode,
		action: settingsActions.openFeatureFlags,
	},
	{
		type: 'divider',
	},
	{
		id: 'switch-account',
		label: formatMessage(messages.switchAccount),
		icon: ArrowLeftRightIcon,
		type: 'submenu',
		options: accountSwitcherOptions.value,
	},
	{
		id: 'sign-out',
		label: formatMessage(commonMessages.signOutButton),
		icon: LogOutIcon,
		tone: 'red',
		action: () => logOut(),
	},
])

async function fetchIntercomToken() {
	const creds = await getCreds()
	if (!creds?.session) {
		throw new Error('Not authenticated')
	}

	const params = new URLSearchParams()
	const rawServerId = route.params.id
	const serverId = Array.isArray(rawServerId) ? rawServerId[0] : rawServerId
	if (route.path.startsWith('/hosting/manage/') && typeof serverId === 'string') {
		params.set('server_id', serverId)
	}
	const query = params.size > 0 ? `?${params.toString()}` : ''

	const response = await tauriFetch(`${config.siteUrl}/api/intercom/messenger-jwt${query}`, {
		method: 'GET',
		headers: {
			Authorization: `Bearer ${creds.session}`,
		},
	})
	if (!response.ok) {
		throw new Error(`Failed to fetch Intercom token: ${response.status}`)
	}
	return await response.json()
}

watch(
	[stateInitialized, showAd, adConsentAvailable],
	async ([ready, showAds, canManageConsent]) => {
		if (!ready) return

		if (showAds) {
			await init_ads_window(true)
			return
		}

		await hide_ads_window(true)
		if (canManageConsent) {
			await init_ads_window()
		}
	},
	{ immediate: true },
)

onMounted(() => {
	invoke('show_window')

	error.setErrorModal(errorModal.value)
	error.setMinecraftAuthErrorModal(minecraftAuthErrorModal.value)
	error.setMinecraftRequiredModal(minecraftRequiredModal.value)

	setContentIncompatibilityWarningModal(incompatibilityWarningModal.value)
	setContentInstallModal(modInstallModal.value)
	setContentInstallModpackAlreadyInstalledModal(contentInstallModpackAlreadyInstalledModal.value)
	setModpackAlreadyInstalledModal(modpackAlreadyInstalledModal.value)
	setServerAddServerToInstanceModal(addServerToInstanceModal.value)
	setServerInstallToPlayModal(installToPlayModal.value)
	setServerUpdateToPlayModal(updateToPlayModal.value)

	void checkUpdates()
})

const mcAccounts = useMinecraftAccounts(appEvents)
provideMinecraftAccounts(
	computed(() => ({
		loginDisabled: mcAccounts.loginDisabled.value,
		refreshValues: mcAccounts.refreshValues,
		setEquippedSkin: mcAccounts.setEquippedSkin,
		setLoginDisabled: mcAccounts.setLoginDisabled,
		login: mcAccounts.login,
	})),
)

useAppEvent('command', handleCommand, appEvents)
useAppEvent('notification', handleLiveNotification, appEvents)

async function markLiveNotificationRead(notification) {
	try {
		await tauriApiClient.labrinth.notifications_v2.markAsRead(notification.id)
	} catch (error) {
		if (error instanceof ModrinthApiError && error.statusCode === 404) {
			console.warn(`notification ${notification.id} could not be marked as read`, error)
			return
		}
		throw error
	}
}

async function respondToServerInvite(notification, action) {
	const serverId = notification.body?.server_id
	if (typeof serverId !== 'string') {
		throw new Error('Missing server ID for invite notification.')
	}

	await tauriApiClient.request(`/servers/${serverId}/invites/${action}`, {
		api: 'archon',
		version: 1,
		method: 'POST',
	})
	await markLiveNotificationRead(notification)

	return serverId
}

async function acceptServerInviteNotification(notification) {
	try {
		const serverId = await respondToServerInvite(notification, 'accept')
		await router.push(`/hosting/manage/${encodeURIComponent(serverId)}`)
		queryClient.invalidateQueries({ queryKey: ['servers'] })
	} catch (error) {
		handleError(error)
	}
}

async function declineServerInviteNotification(notification) {
	try {
		await respondToServerInvite(notification, 'decline')
	} catch (error) {
		handleError(error)
	}
}

function openServerInviteInviterProfile(inviterName) {
	if (!inviterName) return
	void router.push(`/user/${encodeURIComponent(inviterName)}`)
}

async function handleLiveNotification(notification) {
	if (!liveNotificationsEnabled || !notification?.body || notification.read) return

	if (notification.body.type === 'server_invite') {
		if (displayedServerInviteNotifications.has(notification.id)) return

		const generation = liveNotificationGeneration
		displayedServerInviteNotifications.add(notification.id)

		const serverName =
			typeof notification.body.server_name === 'string' ? notification.body.server_name : 'a server'
		const inviterId = notification.body.invited_by
		const invitedBy =
			typeof inviterId === 'string' ? await get_user(inviterId, 'bypass').catch(() => null) : null
		if (generation !== liveNotificationGeneration) return

		const popupNotification = addPopupNotification({
			contentType: 'toast',
			title: serverName,
			type: 'server-invite',
			actorName: invitedBy?.username ?? null,
			actorAvatarUrl: invitedBy?.avatar_url ?? null,
			entityName: serverName,
			autoCloseMs: null,
			onAccept: () => acceptServerInviteNotification(notification),
			onDecline: () => declineServerInviteNotification(notification),
			onOpenActor: () => openServerInviteInviterProfile(invitedBy?.username ?? null),
		})
		serverInvitePopupNotificationIds.add(popupNotification.id)
	}
}

function clearLiveNotifications() {
	liveNotificationGeneration++
	liveNotificationsEnabled = false
	for (const id of serverInvitePopupNotificationIds) {
		popupNotificationManager.removeNotification(id)
	}
	displayedServerInviteNotifications.clear()
	serverInvitePopupNotificationIds.clear()
}

async function handleCommand(e) {
	if (!e) return

	if (e.event === 'RunMRPack') {
		// RunMRPack should directly install a local mrpack given a path
		if (e.path.endsWith('.mrpack')) {
			const location = { type: 'fromFile', path: e.path }
			const preview = await install_get_modpack_preview(location).catch(handleError)
			if (preview?.unknownFile || preview?.externalFilesInModpack.length > 0) {
				const splitPath = e.path.split(/[\\/]/)
				const fileName = splitPath ? splitPath[splitPath.length - 1] : e.path
				unknownPackWarningModal.value?.show(
					() => install_create_modpack_instance(location).then(() => undefined),
					fileName,
					preview.externalFilesInModpack,
				)
			} else {
				await install_create_modpack_instance(location).catch(handleError)
			}
			trackEvent('InstanceCreate', {
				source: 'CreationModalFileDrop',
			})
		}
	} else if (e.event === 'LaunchInstance') {
		const instance = await getInstance(e.id).catch(handleError)
		if (!instance || instance.launch_blocked) return

		if (e.server) {
			await start_join_server(e.id, e.server).catch(handleError)
		} else if (e.singleplayer_world) {
			await start_join_singleplayer_world(e.id, e.singleplayer_world).catch(handleError)
		} else {
			await run(e.id).catch(handleError)
		}
	} else if (e.event === 'PlayHostingServer') {
		await serverPlay.play({ serverId: e.server_id, worldId: e.world_id }).catch(handleError)
	} else if (e.event === 'InstallSharedInstanceInvite') {
		// Remote shared-instance invites are disabled in Solara local-only mode.
		return
	} else if (e.event === 'InstallServer') {
		await router.push(`/project/${e.id}`)
		await playServerProject(e.id).catch(handleError)
	} else if (e.event === 'InstallVersion') {
		const version = await get_version(e.id, 'must_revalidate').catch(handleError)
		if (version) {
			await contentInstall
				.install(version.project_id, version.id, null, 'URLConfirmModal', undefined, undefined, {
					showProjectInfo: true,
				})
				.catch(handleError)
		}
	} else {
		await contentInstall
			.install(e.id, null, null, 'URLConfirmModal', undefined, undefined, { showProjectInfo: true })
			.catch(handleError)
	}
}

const appUpdateDownload = {
	progress: appUpdateState.progress,
	version: ref(),
}
let unlistenUpdateDownload

const {
	metered,
	finishedDownloading,
	downloading,
	restarting,
	availableUpdate,
	updateSize,
	updatesEnabled,
} = appUpdateState
let delayedUpdatePopupTimeout = null

const updatePopupMessages = defineMessages({
	updateAvailable: {
		id: 'app.update-popup.title',
		defaultMessage: 'Update available',
	},
	downloadComplete: {
		id: 'app.update-popup.download-complete',
		defaultMessage: 'Download complete',
	},
	meteredBody: {
		id: 'app.update-popup.body.metered',
		defaultMessage: `Solara Launcher v{version} is available now! Since you're on a metered network, we didn't automatically download it.`,
	},
	downloadedBody: {
		id: 'app.update-popup.body.download-complete',
		defaultMessage: `Solara Launcher v{version} has finished downloading. Reload to update now, or automatically when you close Solara Launcher.`,
	},
	linuxBody: {
		id: 'app.update-popup.body.linux',
		defaultMessage:
			'Solara Launcher v{version} is available. Use your package manager to update for the latest features and fixes!',
	},
	reload: {
		id: 'app.update-popup.reload',
		defaultMessage: 'Reload to update',
	},
	download: {
		id: 'app.update-popup.download',
		defaultMessage: 'Download ({size})',
	},
	changelog: {
		id: 'app.update-popup.changelog',
		defaultMessage: 'Changelog',
	},
})

function clearDelayedUpdatePopup() {
	if (delayedUpdatePopupTimeout !== null) {
		clearTimeout(delayedUpdatePopupTimeout)
		delayedUpdatePopupTimeout = null
	}
}

function getCurrentUpdatePromptStage() {
	return finishedDownloading.value ? 'downloaded' : 'available'
}

function scheduleDelayedUpdatePopup() {
	clearDelayedUpdatePopup()

	const version = availableUpdate.value?.version
	if (!version) {
		return
	}

	const nextPopupTime = getNextAppUpdatePopupTime(version, getCurrentUpdatePromptStage())
	if (nextPopupTime === null) {
		return
	}

	const delay = nextPopupTime - Date.now()
	if (delay <= 0) {
		showDelayedUpdatePopup()
		return
	}

	delayedUpdatePopupTimeout = setTimeout(showDelayedUpdatePopup, Math.min(delay, 2_147_483_647))
}

function showDelayedUpdatePopup() {
	const update = availableUpdate.value
	if (!update) {
		return
	}

	const stage = getCurrentUpdatePromptStage()
	const nextPopupTime = getNextAppUpdatePopupTime(update.version, stage)
	if (nextPopupTime === null) {
		return
	}

	if (Date.now() < nextPopupTime) {
		scheduleDelayedUpdatePopup()
		return
	}

	if (metered.value && !finishedDownloading.value) {
		addPopupNotification({
			contentType: 'standard',
			title: formatMessage(updatePopupMessages.updateAvailable),
			text: formatMessage(updatePopupMessages.meteredBody, { version: update.version }),
			type: 'info',
			autoCloseMs: null,
			buttons: [
				{
					label: formatMessage(updatePopupMessages.download, {
						size: formatBytes(updateSize.value ?? 0),
					}),
					action: () => downloadAvailableAppUpdate(),
					color: 'brand',
				},
				{
					label: formatMessage(updatePopupMessages.changelog),
					action: () => openAppUpdateChangelog(),
					keepOpen: true,
				},
			],
		})
	} else if (finishedDownloading.value) {
		addPopupNotification({
			contentType: 'standard',
			title: formatMessage(updatePopupMessages.downloadComplete),
			text: formatMessage(updatePopupMessages.downloadedBody, {
				version: update.version,
			}),
			type: 'success',
			autoCloseMs: null,
			buttons: [
				{
					label: formatMessage(updatePopupMessages.reload),
					action: () => installAvailableAppUpdate(),
					color: 'brand',
				},
				{
					label: formatMessage(updatePopupMessages.changelog),
					action: () => openAppUpdateChangelog(),
					keepOpen: true,
				},
			],
		})
	} else {
		scheduleDelayedUpdatePopup()
		return
	}

	markAppUpdatePopupShown(update.version, stage)
}

const shownStartupUpdateModalForVersion = new Set()
const latestAvailableUpdateDetails = ref(null)

function tryShowStartupUpdateModal() {
	const details = latestAvailableUpdateDetails.value
	if (!details?.version) return
	if (shownStartupUpdateModalForVersion.has(details.version)) return
	if (!stateInitialized.value || !newUpdateModal.value || restarting.value) return
	shownStartupUpdateModalForVersion.add(details.version)
	newUpdateModal.value.show(details)
}

watch([stateInitialized, newUpdateModal], () => {
	nextTick(() => {
		tryShowStartupUpdateModal()
	})
})

function applySolaraUpdateStatus(status) {
	if (!status || typeof status !== 'object') return

	const stage = status.stage ?? status.state ?? ''

	if (stage === 'unsupported') {
		updatesEnabled.value = false
		return
	}

	updatesEnabled.value = true
	downloading.value = stage === 'downloading'
	restarting.value = stage === 'installing'
	appUpdateState.installQueued.value = Boolean(status.installQueued)

	if (typeof status.progressPercent === 'number') {
		appUpdateDownload.progress.value = Math.max(0, Math.min(1, status.progressPercent / 100))
	} else if (typeof status.downloaded === 'number' && typeof status.total === 'number' && status.total > 0) {
		appUpdateDownload.progress.value = Math.max(0, Math.min(1, status.downloaded / status.total))
	} else if (stage === 'ready' || stage === 'installing') {
		appUpdateDownload.progress.value = 1
	}

	const availableVer = status.availableVersion ?? status.publicVersion ?? status.version
	const isAvailable =
		(['available', 'downloading', 'ready', 'installing', 'waiting-for-idle'].includes(stage) ||
			status.available === true) &&
		!!availableVer

	if (isAvailable && availableVer) {
		const notes = status.releaseNotes ?? status.notes ?? latestAvailableUpdateDetails.value?.notes ?? null
		const publishedAt = status.publishedAt ?? latestAvailableUpdateDetails.value?.publishedAt ?? null
		const details = {
			version: availableVer,
			currentVersion: status.currentVersion,
			notes,
			publishedAt,
		}
		latestAvailableUpdateDetails.value = details
		availableUpdate.value = {
			rid: 1,
			version: availableVer,
			currentVersion: status.currentVersion,
		}
		metered.value = false
		finishedDownloading.value = stage === 'ready' || stage === 'installing' || stage === 'waiting-for-idle'
		markAppUpdateActionable(availableVer, finishedDownloading.value ? 'downloaded' : 'available')

		if (stage !== 'installing') {
			nextTick(() => {
				tryShowStartupUpdateModal()
			})
		}
	} else if (
		stage === 'upToDate' ||
		stage === 'up-to-date' ||
		status.available === false
	) {
		latestAvailableUpdateDetails.value = null
		availableUpdate.value = null
		finishedDownloading.value = false
		downloading.value = false
		appUpdateState.installQueued.value = false
		appUpdateState.justCheckedUpToDate.value = true
		setTimeout(() => {
			appUpdateState.justCheckedUpToDate.value = false
		}, 3500)
	}
}

async function checkUpdates(manual = false) {
	try {
		appUpdateState.isCheckingUpdates.value = true
		if (!unlistenUpdateDownload) {
			unlistenUpdateDownload = await listen('app-update-status', (event) => {
				applySolaraUpdateStatus(event.payload)
			})
		}
		const status = await invoke('check_app_update')
		applySolaraUpdateStatus(status)
		if (manual && availableUpdate.value) {
			newUpdateModal.value?.show(
				latestAvailableUpdateDetails.value ?? {
					version: availableUpdate.value.version,
					currentVersion: availableUpdate.value.currentVersion,
				},
			)
		}
	} catch (e) {
		console.warn('Update check failed:', e)
	} finally {
		appUpdateState.isCheckingUpdates.value = false
	}

	clearDelayedUpdatePopup()
	delayedUpdatePopupTimeout = setTimeout(
		() => {
			void checkUpdates()
		},
		5 /* min */ * 60 /* sec */ * 1000 /* ms */,
	)
}

appUpdateState.manualCheckTrigger.value = () => checkUpdates(true)
appUpdateState.showUpdateModalTrigger.value = (details) => {
	newUpdateModal.value?.show(
		details ??
			latestAvailableUpdateDetails.value ?? {
				version: availableUpdate.value?.version,
				currentVersion: availableUpdate.value?.currentVersion,
			},
	)
}

async function downloadAvailableUpdate() {
	return installUpdate()
}

async function installUpdate() {
	if (restarting.value) {
		return
	}
	try {
		const status = await invoke('install_app_update')
		applySolaraUpdateStatus(status)
	} catch (e) {
		downloading.value = false
		restarting.value = false
		appUpdateState.installQueued.value = false
		handleError(e)
	}
}

setAppUpdateActions({
	download: downloadAvailableUpdate,
	install: installUpdate,
	changelog: () => openUrl('https://github.com/Solara-Inc-Development/solara-launcher/releases'),
})

async function openModrinthProjectLinkInApp(parsed) {
	const { slug, pathSuffix, url } = parsed
	const loadToken = loading.begin()
	try {
		const { id } = await tauriApiClient.labrinth.projects_v2.check(slug)
		const query = mergeUrlQuery(route.query, url)
		await router.push({
			path: `/project/${id}${pathSuffix}`,
			query,
			hash: url.hash || undefined,
		})
	} catch (err) {
		if (err instanceof ModrinthApiError && err.statusCode === 404) {
			openUrl(url.href)
		} else {
			handleError(err)
		}
	} finally {
		loading.end(loadToken)
	}
}

function handleClick(e) {
	let target = e.target
	while (target != null) {
		if (target.matches('a')) {
			if (
				target.href &&
				['http://', 'https://', 'mailto:', 'tel:'].some((v) => target.href.startsWith(v)) &&
				!target.classList.contains('router-link-active') &&
				!target.href.startsWith('http://localhost') &&
				!target.href.startsWith('https://tauri.localhost') &&
				!target.href.startsWith('http://tauri.localhost')
			) {
				const userPath = parse_modrinth_user_link(target.href)
				const parsed = parseModrinthLink(target.href)
				if (userPath) {
					void router.push(userPath)
				} else if (target.target !== '_blank' && parsed) {
					void openModrinthProjectLinkInApp(parsed)
				} else {
					openUrl(target.href)
				}
			}
			e.preventDefault()
			break
		}
		target = target.parentElement
	}
}

function handleAuxClick(e) {
	// disables middle click -> new tab
	if (e.button === 1) {
		e.preventDefault()
		// instead do a left click
		const event = new MouseEvent('click', {
			view: window,
			bubbles: true,
			cancelable: true,
		})
		e.target.dispatchEvent(event)
	}
}

function handleContextMenu(event) {
	const target = event.target
	if (target instanceof Element) {
		if (target.closest('img, textarea, [contenteditable="true"]')) return
		const input = target.closest('input')
		if (
			input &&
			!['button', 'checkbox', 'radio', 'submit', 'reset', 'file', 'range'].includes(input.type)
		) {
			return
		}
	}

	const selection = window.getSelection()
	if (
		target instanceof Node &&
		selection &&
		!selection.isCollapsed &&
		selection.containsNode(target, true)
	) {
		return
	}

	event.preventDefault()
}

provideAppUpdateDownloadProgress(appUpdateDownload)
</script>

<template>
	<TooltipDirective />
	<SplashScreen v-if="!stateFailed" ref="splashScreen" data-tauri-drag-region />
	<div id="teleports"></div>
	<AccountSwitchOverlay :show="isSwitchingAccount" />
	<div
		v-if="stateInitialized"
		class="app-grid-layout relative"
		:class="{ 'disable-advanced-rendering': !appTheme.advancedRendering }"
	>
		<Transition name="fade">
			<div
				v-if="restarting"
				data-tauri-drag-region
				class="inset-0 fixed bg-black/80 backdrop-blur z-[200] flex items-center justify-center"
			>
				<span
					data-tauri-drag-region
					class="flex items-center gap-4 text-contrast font-semibold text-xl select-none cursor-default"
				>
					<RefreshCwIcon data-tauri-drag-region class="animate-spin w-6 h-6" />
					{{ formatMessage(messages.restarting) }}
				</span>
			</div>
		</Transition>
		<AppSettingsModal ref="appSettingsModal" />
		<NewUpdateModal ref="newUpdateModal" />
		<Suspense>
			<CatalogFeatureUnavailableModal ref="catalogUnavailableModal" />
		</Suspense>
		<CreationFlowModal
			ref="installationModal"
			type="instance"
			show-snapshot-toggle
			:fetch-existing-instance-names="fetchExistingInstanceNames"
			:search-projects="searchProjects"
			:prepare-project-install="prepareCreationProjectInstall"
			:create-project-install="handleCreateAndInstall"
			:get-loader-manifest="getLoaderManifest"
			:randomize-instance-icon="randomizeCreationIcon"
			:customize-instance-icon="customizeCreationIcon"
			@create="handleCreate"
			@browse-modpacks="handleBrowseModpacks"
		>
			<template #instance-option>
				<SolaraRustOption
					v-if="showSolaraRust"
					@created="
						(inst) => {
							installationModal?.hide()
							void router.push(`/solara-rust/${encodeURIComponent(inst.id)}`)
						}
					"
				/>
			</template>
		</CreationFlowModal>
		<IconEditorModal
			ref="creationIconEditorModal"
			:config="creationGeneratedIcon?.config"
			@saved="onCreationIconSaved"
		/>
		<UnknownPackWarningModal ref="unknownPackWarningModal" />
		<InstanceActionModals ref="instanceActionModals" />
		<aside
			aria-label="Primary navigation"
			class="app-grid-navbar bg-bg-raised flex flex-col items-center px-3 pt-1.5 pb-2.5 gap-1 w-[var(--left-bar-width)]"
		>
			<NavButton
				label="Home"
				v-tooltip.right="compactNav ? formatMessage(messages.home) : undefined"
				to="/"
				:is-primary="(r) => r.path === '/'"
			>
				<PixelGlyph name="home" />
			</NavButton>
			<NavButton
				label="Library"
				v-tooltip.right="compactNav ? 'Library' : undefined"
				to="/library"
				:is-primary="(r) => r.path === '/library'"
				:is-subpage="
					(r) =>
						Boolean((r.path.startsWith('/browse') || r.path.startsWith('/project')) && r.query.i)
				"
			>
				<PixelGlyph name="library" />
			</NavButton>
			<NavButton
				label="Modpacks"
				v-tooltip.right="compactNav ? 'Modpacks' : undefined"
				to="/browse/modpack"
				:is-primary="(r) => r.path.startsWith('/browse') && !r.query.i && !r.query.sid"
				:is-subpage="(r) => r.path.startsWith('/project') && !r.query.i && !r.query.sid"
			>
				<PixelGlyph name="modpacks" />
			</NavButton>
			<NavButton
				label="Skin Studio"
				v-if="appSettings.showSkinSelectorInSidebar"
				v-tooltip.right="compactNav ? 'Skin Studio' : undefined"
				to="/skins"
				:is-primary="(r) => r.path.startsWith('/skins')"
			>
				<PixelGlyph name="skins" />
			</NavButton>
			<NavButton
				label="Gallery"
				v-tooltip.right="compactNav ? 'Gallery' : undefined"
				to="/screenshots"
				:is-primary="(r) => r.path === '/screenshots'"
			>
				<PixelGlyph name="gallery" />
			</NavButton>
			<div
				role="separator"
				aria-orientation="horizontal"
				class="nav-divider"
			/>
			<suspense>
				<QuickInstanceSwitcher />
			</suspense>
			<NavButton
				label="New instance"
				variant="cta"
				v-tooltip.right="compactNav ? formatMessage(messages.createNewInstance) : undefined"
				:to="() => void installationModal?.show()"
				:disabled="offline"
			>
				<PlusIcon />
			</NavButton>
			<div
				role="separator"
				aria-orientation="horizontal"
				class="w-7 h-px my-0.5 shrink-0 rounded-full bg-[color-mix(in_srgb,var(--color-contrast)_16%,transparent)]"
			/>
			<NavButton
				label="Settings"
				v-tooltip.right="compactNav ? formatMessage(commonMessages.settingsLabel) : undefined"
				:to="settingsActions.openSettings"
			>
				<SettingsIcon />
			</NavButton>
		</aside>
		<AppTitleBar
			:can-navigate-back="canNavigateBack"
			:can-navigate-forward="canNavigateForward"
			@create-instance="installationModal?.show()"
			@open-settings="settingsActions.openSettings()"
		/>
	</div>
	<div
		v-if="stateInitialized"
		class="app-contents"
		:class="{
			'disable-advanced-rendering': !appTheme.advancedRendering,
		}"
	>
		<div class="app-viewport flex-grow router-view">
			<div
				class="loading-indicator-container h-8 fixed z-50 pointer-events-none"
				:style="{
					top: 'calc(var(--top-bar-height))',
					left: 'calc(var(--left-bar-width))',
					width: 'calc(100% - var(--left-bar-width) - var(--frame-inset) - var(--right-bar-width))',
				}"
			>
				<LoadingBar position="absolute" />
			</div>
			<div
				v-if="appSettings.featureFlags.page_path"
				class="absolute bottom-0 left-0 m-2 bg-tooltip-bg text-tooltip-text font-semibold rounded-full px-2 py-1 text-xs z-50"
			>
				{{ route.fullPath }}
			</div>
			<div
				id="background-teleport-target"
				class="absolute h-full -z-10 rounded-[--radius-xl] overflow-hidden"
				:style="{
					width: 'calc(100% - var(--right-bar-width))',
				}"
			></div>
			<div id="sidebar-teleport-target" class="hidden" aria-hidden="true"></div>
			<Admonition
				v-if="criticalErrorMessage"
				type="critical"
				:header="criticalErrorMessage.header"
				class="m-6 mb-0"
			>
				<div
					class="markdown-body text-primary"
					v-html="renderString(criticalErrorMessage.body ?? '')"
				></div>
			</Admonition>
			<Admonition
				v-if="authUnreachable"
				type="warning"
				:header="formatMessage(messages.authUnreachableHeader)"
				class="m-6 mb-0"
			>
				{{ formatMessage(messages.authUnreachableBody) }}
				<template #top-right-actions>
					<button
						type="button"
						class="inline-flex items-center gap-1.5 rounded-lg border border-current/25 bg-transparent px-2.5 py-1 text-xs font-medium text-inherit transition-opacity hover:opacity-85 disabled:cursor-not-allowed disabled:opacity-60"
						:disabled="authReachabilityChecking"
						@click="recheckAuthReachability"
					>
						<RefreshCwIcon
							class="h-3.5 w-3.5"
							:class="{ 'animate-spin': authReachabilityChecking }"
						/>
						<span>{{ authReachabilityChecking ? 'Checking...' : 'Retry' }}</span>
					</button>
				</template>
			</Admonition>
			<RouterView v-slot="{ Component }">
				<template v-if="Component">
					<Suspense @pending="onSuspensePending" @resolve="onSuspenseResolve">
						<component :is="Component"></component>
					</Suspense>
				</template>
			</RouterView>
		</div>

	</div>
	<I18nDebugPanel />
	<NotificationPanel :has-sidebar="false" />
	<PopupNotificationPanel :has-sidebar="false" />
	<ErrorModal ref="errorModal" />
	<MinecraftAuthErrorModal ref="minecraftAuthErrorModal" />
	<MinecraftRequiredModal ref="minecraftRequiredModal" />
	<ContentInstallModal
		ref="modInstallModal"
		:instances="contentInstallInstances"
		:compatible-loaders="contentInstallLoaders"
		:game-versions="contentInstallGameVersions"
		:loading="contentInstallLoading"
		:default-tab="contentInstallDefaultTab"
		:preferred-loader="contentInstallPreferredLoader"
		:preferred-game-version="contentInstallPreferredGameVersion"
		:release-game-versions="contentInstallReleaseGameVersions"
		:project-info="contentInstallProjectInfo"
		:randomize-icon="randomizeCreationIcon"
		:customize-icon="customizeContentInstallIcon"
		@install="handleInstallToInstance"
		@create-and-install="handleCreateAndInstall"
		@navigate="handleContentInstallNavigate"
		@cancel="handleContentInstallCancel"
	/>
	<ModpackAlreadyInstalledModal
		ref="modpackAlreadyInstalledModal"
		@create-anyway="handleModpackDuplicateCreateAnyway"
		@go-to-instance="handleModpackDuplicateGoToInstance"
	/>
	<AddServerToInstanceModal ref="addServerToInstanceModal" />
	<ContentUpdaterModal
		ref="incompatibilityWarningModal"
		mode="incompatibility-warning"
		:versions="contentInstallIncompatibilityWarningVersions"
		:current-game-version="contentInstallIncompatibilityWarningCurrentGameVersion"
		:current-loader="contentInstallIncompatibilityWarningCurrentLoader"
		current-version-id=""
		:is-app="true"
		:project-type="contentInstallIncompatibilityWarningProjectType"
		:project-icon-url="contentInstallIncompatibilityWarningProjectIconUrl"
		:project-name="contentInstallIncompatibilityWarningProjectName"
		:warning="contentInstallIncompatibilityWarningMessage"
		:action-loading="contentInstallIncompatibilityWarningInstalling"
		@update="handleContentInstallIncompatibilityWarningInstall"
		@cancel="handleContentInstallIncompatibilityWarningCancel"
	/>
	<ModpackAlreadyInstalledModal
		ref="contentInstallModpackAlreadyInstalledModal"
		@create-anyway="handleContentInstallModpackDuplicateCreateAnyway"
		@go-to-instance="handleContentInstallModpackDuplicateGoToInstance"
	/>
	<InstallToPlayModal ref="installToPlayModal" :show-external-warnings="false" />
	<UpdateToPlayModal ref="updateToPlayModal" :show-external-warnings="false" />
</template>

<style lang="scss" scoped>
.app-grid-layout,
.app-contents {
	--top-bar-height: 3.6rem;
	--frame-inset: 0.65rem;
	--right-bar-width: 0px;
}

.app-grid-layout {
	display: grid;
	grid-template: 'status status' 'nav dummy';
	grid-template-columns: auto 1fr;
	grid-template-rows: auto minmax(0, 1fr);
	position: relative;
	background-color: var(--solara-chrome);
	height: 100vh;
}

.nav-divider {
	width: 88%;
	height: 1px;
	margin: .75rem 0;
	background: var(--surface-5);
}

.app-grid-navbar {
	grid-area: nav;
	background-color: var(--solara-chrome);
	min-height: 0;
	position: relative;
	z-index: 2;

	> :deep(*) {
		flex-shrink: 0;
	}
}

[data-tauri-drag-region-exclude] {
	-webkit-app-region: no-drag;
}

.app-contents {
	position: absolute;
	z-index: 1;
	left: var(--left-bar-width);
	top: var(--top-bar-height);
	right: var(--frame-inset);
	bottom: var(--frame-inset);
	height: calc(100vh - var(--top-bar-height) - var(--frame-inset));
	background-color: var(--color-bg);
	border-radius: 1.2rem;
	overflow: hidden;

	display: grid;
	grid-template-columns: minmax(0, 1fr);
}

.loading-indicator-container {
	border-top-left-radius: var(--radius-xl);
	border-top-right-radius: var(--radius-xl);
	overflow: hidden;
}

.disable-advanced-rendering {
	&.app-contents::before {
		box-shadow: none;
	}

	*,
	:deep(*) {
		box-shadow: none !important;
		--tw-drop-shadow:;
	}
}

.app-viewport {
	flex-grow: 1;
	height: 100%;
	overflow: auto;
	overflow-x: hidden;
	scrollbar-gutter: stable;
}

.app-contents::before {
	z-index: 30;
	content: '';
	position: fixed;
	left: var(--left-bar-width);
	top: var(--top-bar-height);
	right: var(--frame-inset);
	bottom: var(--frame-inset);
	border-radius: 1.2rem;
	box-shadow: none;
	border-color: var(--surface-5);
	border-width: 1px;
	border-style: solid;
	pointer-events: none;
}

@media (prefers-reduced-motion: no-preference) {
	.nav-button-animated-enter-active {
		transition: all 0.5s cubic-bezier(0.15, 1.4, 0.64, 0.96);
	}

	.nav-button-animated-leave-active {
		transition: all 0.25s ease;
	}

	.nav-button-animated-enter-active {
		position: relative;
	}

	.nav-button-animated-enter-active::before {
		content: '';
		inset: 0;
		border-radius: 100vw;
		background-color: var(--color-brand-highlight);
		position: absolute;
		animation: pop 0.5s ease-in forwards;
		opacity: 0;
	}

	@keyframes pop {
		0% {
			scale: 0.5;
		}
		50% {
			opacity: 0.5;
		}
		100% {
			scale: 1.5;
		}
	}

	.nav-button-animated-enter-from {
		scale: 0.5;
		translate: -2rem 0;
		opacity: 0;
	}

	.nav-button-animated-leave-to {
		scale: 0.75;
		opacity: 0;
	}

	.fade-enter-active {
		transition: 0.25s ease-in-out;
	}

	.fade-enter-from {
		opacity: 0;
	}
}
</style>
<style>
:root {
	--top-bar-height: 3.6rem;
	--left-bar-width: 12.65rem;
}

@media (max-width: 1149px) {
	:root { --left-bar-width: 4.25rem; }
}

.os-theme-dark,
.os-theme-light {
	--os-handle-bg: var(--color-scrollbar) !important;
	--os-handle-bg-hover: var(--color-scrollbar) !important;
	--os-handle-bg-active: var(--color-scrollbar) !important;
}

.windows {
	.fake-appbar {
		height: 2.5rem !important;
	}

	.info-card {
		right: 22rem;
	}

	.profile-card {
		right: 8rem;
	}
}
</style>
