import { computed, onBeforeUnmount, onMounted, ref, shallowRef, triggerRef, watch } from 'vue'

import { readPreference, savePreference } from './preferences'
import aurora from './aurora.png'
import bastion from './bastion.png'
import blossom from './blossom.png'
import canyon from './canyon.png'
import cavern from './cavern.png'
import citadel from './citadel.png'
import day from './day.png'
import dusk from './dusk.png'
import embers from './embers.png'
import endspire from './endspire.png'
import frost from './frost.png'
import grove from './grove.png'
import jungle from './jungle.png'
import lagoon from './lagoon.png'
import lookout from './lookout.png'
import meadow from './meadow.png'
import mushroom from './mushroom.png'
import night from './night.png'
import shrine from './shrine.png'
import twilight from './twilight.png'

export const scenes = { day, dusk, night, lookout }
export type Scene = keyof typeof scenes
export const sceneOptions = [
	{ id: 'auto', label: 'Local time' },
	{ id: 'day', label: 'Daylight' },
	{ id: 'dusk', label: 'Sunset' },
	{ id: 'night', label: 'Moonlight' },
	{ id: 'lookout', label: 'Lookout' },
] as const

export const covers = [
	{ label: 'Grove', src: grove },
	{ label: 'Cherry lake', src: blossom },
	{ label: 'Frost', src: frost },
	{ label: 'Canyon', src: canyon },
	{ label: 'Twilight', src: twilight },
	{ label: 'Embers', src: embers },
	{ label: 'Coral lagoon', src: lagoon },
	{ label: 'Mushroom isle', src: mushroom },
	{ label: 'Bamboo canopy', src: jungle },
	{ label: 'Endspire', src: endspire },
	{ label: 'Crimson bastion', src: bastion },
	{ label: 'Sunlit meadow', src: meadow },
	{ label: 'Aurora fjord', src: aurora },
	{ label: 'Sky citadel', src: citadel },
	{ label: 'Lush cavern', src: cavern },
	{ label: 'Lantern shrine', src: shrine },
]
const overrides = shallowRef(new Map<string, string>())
const assignedCovers = shallowRef(new Map<string, number>())
let knownInstanceIds: string[] = []

function coverKey(id: string) {
	return 'solara.instance.cover.' + id
}

function baseCoverIndex(id: string): number {
	let hash = 0
	for (const char of id) hash = (hash * 31 + char.charCodeAt(0)) >>> 0
	// Keep world0..world3 mapping cleanly to the original 6 (world0 -> Grove)
	if (/^world\d+$/.test(id)) return hash % 6
	return ((hash >>> 3) ^ (hash >>> 11)) % covers.length
}

function recomputeAssignedCovers() {
	const next = new Map<string, number>()
	const used = new Set<number>()
	const orderedIds = [...new Set(knownInstanceIds)].sort((a, b) => a.localeCompare(b))

	for (const id of orderedIds) {
		const preferred = coverChoice(id)
		const customIndex = covers.findIndex((cover) => cover.label === preferred)
		if (customIndex !== -1) {
			next.set(id, customIndex)
			used.add(customIndex)
		}
	}

	for (const id of orderedIds) {
		if (next.has(id)) continue
		if (used.size >= covers.length) used.clear()
		const start = baseCoverIndex(id)
		let chosen = start
		for (let offset = 0; offset < covers.length; offset++) {
			const candidate = (start + offset) % covers.length
			if (!used.has(candidate)) {
				chosen = candidate
				break
			}
		}
		used.add(chosen)
		next.set(id, chosen)
	}

	assignedCovers.value = next
	triggerRef(assignedCovers)
}

export function syncInstanceCovers(ids: readonly string[]) {
	const uniqueSorted = [...new Set(ids.filter(Boolean))].sort((a, b) => a.localeCompare(b))
	if (
		uniqueSorted.length === knownInstanceIds.length &&
		uniqueSorted.every((id, index) => id === knownInstanceIds[index])
	) {
		return
	}
	knownInstanceIds = uniqueSorted
	recomputeAssignedCovers()
}

export function chooseCover(id: string, label: string) {
	overrides.value.set(id, label)
	triggerRef(overrides)
	savePreference(coverKey(id), label)
	if (knownInstanceIds.length > 0) {
		recomputeAssignedCovers()
	}
}

export function coverChoice(id: string) {
	if (!overrides.value.has(id)) overrides.value.set(id, readPreference(coverKey(id)) ?? '')
	return overrides.value.get(id) ?? ''
}

export function biomeCover(id: string) {
	return coverFor(id).src
}

export function coverFor(id: string) {
	const preferred = coverChoice(id)
	const custom = covers.find((cover) => cover.label === preferred)
	if (custom) return custom
	const assigned = assignedCovers.value.get(id)
	if (assigned !== undefined && covers[assigned]) return covers[assigned]
	return covers[baseCoverIndex(id)]
}

type Choice = 'auto' | Scene

export function localScene(hour: number): Scene {
	if (hour < 5 || hour >= 20) return 'night'
	if (hour < 7 || hour >= 17) return 'dusk'
	return 'day'
}

const key = 'solara.home.scene'
const saved = readPreference(key)
const choice = ref<Choice>(sceneOptions.find((item) => item.id === saved)?.id ?? 'auto')
watch(choice, (value) => savePreference(key, value))

export function useScenery() {
	const current = ref(localScene(new Date().getHours()))
	const scene = computed(() => (choice.value === 'auto' ? current.value : choice.value))

	// Wake up only at the next local boundary, including after sleep or a timezone change.
	let timer: number | undefined
	function sync() {
		window.clearTimeout(timer)
		if (document.hidden) return
		const now = new Date()
		current.value = localScene(now.getHours())
		const next = new Date(now)
		next.setHours([5, 7, 17, 20].find((hour) => hour > now.getHours()) ?? 29, 0, 0, 0)
		timer = window.setTimeout(sync, next.getTime() - now.getTime())
	}

	onMounted(() => {
		sync()
		window.addEventListener('focus', sync)
		document.addEventListener('visibilitychange', sync)
	})
	onBeforeUnmount(() => {
		window.clearTimeout(timer)
		window.removeEventListener('focus', sync)
		document.removeEventListener('visibilitychange', sync)
	})
	return { choice, current, scene }
}

const featuredKey = 'solara.home.instance'
export function saveFeatured(id: string) {
	savePreference(featuredKey, id)
}
export function readFeatured() {
	return readPreference(featuredKey)
}
