import { injectNotificationManager } from '@modrinth/ui'
import { useQueryClient } from '@tanstack/vue-query'
import { ref } from 'vue'

import { FAVORITES_GROUP_ID, set_group_memberships } from '@/helpers/instance-groups'
import type { GameInstance } from '@/helpers/types'
import { instanceListQueryOptions } from '@/pages/instance/query-options'

const pending = ref(new Set<string>())

export function isFavorite(instance: GameInstance) {
	return instance.group_ids?.includes(FAVORITES_GROUP_ID) ?? false
}

export function playSeconds(instance: GameInstance) {
	return (instance.submitted_time_played || 0) + (instance.recent_time_played || 0)
}

export function useFavorites() {
	const queryClient = useQueryClient()
	const { handleError } = injectNotificationManager()

	async function toggleFavorite(instance: GameInstance) {
		if (pending.value.has(instance.id)) return
		pending.value.add(instance.id)
		try {
			const groups = instance.group_ids ?? []
			await set_group_memberships([
				{
					instance_id: instance.id,
					group_ids: isFavorite(instance)
						? groups.filter((id) => id !== FAVORITES_GROUP_ID)
						: [...groups, FAVORITES_GROUP_ID],
				},
			])
			await queryClient.invalidateQueries({
				queryKey: instanceListQueryOptions().queryKey,
			})
		} catch (error) {
			handleError(error)
		} finally {
			pending.value.delete(instance.id)
		}
	}

	return { pending, toggleFavorite }
}
