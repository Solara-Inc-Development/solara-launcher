import { ref } from 'vue'

import { readPreference, savePreference } from './preferences'

const key = 'solara.reduce-motion'
export const reducedMotion = ref(readPreference(key) === 'true')

document.documentElement.toggleAttribute('data-reduce-motion', reducedMotion.value)

export function setReducedMotion(enabled: boolean) {
	reducedMotion.value = enabled
	document.documentElement.toggleAttribute('data-reduce-motion', enabled)
	savePreference(key, String(enabled))
}
