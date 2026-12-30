import { ModrinthApiError, type RetryConfig } from '@modrinth/api-client'

/**
 * Solara-owned HTTP resilience policy for desktop catalog requests.
 *
 * Replaces dead upstream node-panel middleware with explicit timeouts,
 * bounded retries for transient weak-internet failures, and fail-fast
 * detection for disabled upstream hosts.
 */
export const SOLARA_HTTP_TIMEOUT_MS = 12_000
export const SOLARA_RETRY_MAX_ATTEMPTS = 2
export const SOLARA_RETRY_INITIAL_DELAY_MS = 400
export const SOLARA_RETRY_MAX_DELAY_MS = 2_500
export const SOLARA_RETRYABLE_STATUS_CODES = [408, 429, 502, 503, 504]
export const DISABLED_UPSTREAM_HOST = 'disabled.invalid'

export function isDisabledUpstreamUrl(rawUrl: string): boolean {
	try {
		const parsed = new URL(rawUrl)
		return parsed.hostname === DISABLED_UPSTREAM_HOST
	} catch {
		return false
	}
}

export function shouldRetryCatalogError(error: unknown): boolean {
	if (error instanceof ModrinthApiError) {
		const status = error.statusCode
		if (typeof status === 'number') {
			return SOLARA_RETRYABLE_STATUS_CODES.includes(status)
		}
		return false
	}
	if (error instanceof DOMException && error.name === 'AbortError') {
		return false
	}
	if (error instanceof Error && isDisabledUpstreamUrl(error.message)) {
		return false
	}
	return error instanceof TypeError
}

export function createSolaraRetryConfig(): RetryConfig {
	return {
		maxAttempts: SOLARA_RETRY_MAX_ATTEMPTS,
		backoffStrategy: 'exponential',
		initialDelay: SOLARA_RETRY_INITIAL_DELAY_MS,
		maxDelay: SOLARA_RETRY_MAX_DELAY_MS,
		retryableStatusCodes: SOLARA_RETRYABLE_STATUS_CODES,
		retryOnNetworkError: true,
		shouldRetry: (error) => shouldRetryCatalogError(error),
	}
}
