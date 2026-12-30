import {
	AuthFeature,
	RetryFeature,
	TauriModrinthClient,
	VerboseLoggingFeature,
} from '@modrinth/api-client'
import { getVersion } from '@tauri-apps/api/app'

import { config, launcherUserAgent } from '@/config'
import { get as getCreds } from '@/helpers/mr_auth'
import { createLocalFileUploader } from '@/platform/adapters/local-file-upload'
import {
	createSolaraRetryConfig,
	SOLARA_HTTP_TIMEOUT_MS,
} from '@/platform/solara-http-policy'

export function createAppClient(): TauriModrinthClient {
	const appVersion = getVersion()

	return new TauriModrinthClient({
		userAgent: async () => launcherUserAgent(await appVersion),
		timeout: SOLARA_HTTP_TIMEOUT_MS,
		labrinthBaseUrl: config.labrinthBaseUrl,
		archonBaseUrl: config.archonBaseUrl,
		sharedInstancesBaseUrl: config.sharedInstancesBaseUrl,
		localFileUploader: createLocalFileUploader(),
		features: [
			new AuthFeature({
				token: async () => (await getCreds())?.session,
			}),
			new RetryFeature(createSolaraRetryConfig()),
			new VerboseLoggingFeature(),
		],
	})
}
