import type { Ref } from 'vue'

import { createContext } from './context'

export interface LoadingStateProvider {
	readonly pending: Readonly<Ref<boolean>>
	readonly barEnabled: Readonly<Ref<boolean>>
	begin(): symbol
	end(token: symbol): void
	beginManual(durationMs?: number): void
	setEnabled(enabled: boolean): void
}

export const [injectLoadingState, provideLoadingState] = createContext<LoadingStateProvider>(
	'root',
	'loadingState',
)
