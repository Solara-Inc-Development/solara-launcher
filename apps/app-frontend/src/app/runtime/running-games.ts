import { createContext } from '@modrinth/ui'
import { computed, shallowRef } from 'vue'

import { useAppEvent } from '@/composables/use-app-event'
import { get_all } from '@/helpers/process'
import type { AppEvents } from '@/providers/app-events'

type RunningGame = { instance_id: string; uuid: string }

export function createRunningGames(events: AppEvents, handleError: (error: unknown) => void) {
	const processes = shallowRef<RunningGame[]>([])
	const ids = computed(() => new Set(processes.value.map((game) => game.instance_id)))
	let pending: Promise<void> | undefined
	let dirty = false

	// An event arriving during IPC must trigger a fresh read after the current one.
	function refresh() {
		dirty = true
		return (pending ??= Promise.resolve().then(async () => {
			try {
				while (dirty) {
					dirty = false
					try {
						processes.value = (await get_all()) ?? []
					} catch (error) {
						handleError(error)
					}
				}
			} finally {
				pending = undefined
			}
		}))
	}

	useAppEvent('process', refresh, events)
	return { processes, ids, refresh }
}

export const [useRunningGames, provideRunningGames] = createContext<
	ReturnType<typeof createRunningGames>
>('root', 'runningGames')
