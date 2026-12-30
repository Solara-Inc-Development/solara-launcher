import { inject, provide, type InjectionKey } from 'vue'

/**
 * Independent typed Vue context helper for Solara Launcher.
 */
export function createContext<T>(consumerName: string, keyName = consumerName) {
	const key: InjectionKey<T> = Symbol(`solara:${keyName}`)

	function provideContext(value: T): T {
		provide(key, value)
		return value
	}

	function injectContext(): T
	function injectContext(fallback: T): T
	function injectContext(fallback?: T): T {
		const value = inject(key, fallback as T)
		if (value === undefined) {
			throw new Error(`[solara-ui] Missing context "${consumerName}" (provide it in an ancestor component).`)
		}
		return value
	}

	return [injectContext, provideContext] as const
}
