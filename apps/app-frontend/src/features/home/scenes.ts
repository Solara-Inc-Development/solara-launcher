import { computed, onBeforeUnmount, onMounted, ref, shallowRef, triggerRef, watch } from 'vue'

import { readPreference, savePreference } from './preferences'
import blossom from './blossom.png'
import canyon from './canyon.png'
import day from './day.png'
import dusk from './dusk.png'
import embers from './embers.png'
import frost from './frost.png'
import grove from './grove.png'
import lookout from './lookout.png'
import night from './night.png'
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
]
const overrides = shallowRef(new Map<string, string>())

function coverKey(id: string) {
	return 'solara.instance.cover.' + id
}

export function chooseCover(id: string, label: string) {
	overrides.value.set(id, label)
	triggerRef(overrides)
	savePreference(coverKey(id), label)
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
	let hash = 0
	for (const char of id) hash = (hash * 31 + char.charCodeAt(0)) >>> 0
	return covers[hash % covers.length]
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
