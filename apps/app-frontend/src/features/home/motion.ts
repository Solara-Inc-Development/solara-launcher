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

// A shared observer avoids a timer or requestAnimationFrame loop per scene.
let observer: IntersectionObserver | undefined
let targets = 0
function updateFocus(event?: Event) {
	const focused = event?.type === 'focus' || (event?.type !== 'blur' && document.hasFocus())
	document.documentElement.toggleAttribute('data-window-active', focused && !document.hidden)
}
export const landscapeMotion = {
	mounted(el: HTMLElement) {
		if (!observer) {
			observer = new IntersectionObserver((entries) => {
				for (const { target, isIntersecting } of entries) {
					target.toggleAttribute('data-in-view', isIntersecting)
				}
			})
			window.addEventListener('focus', updateFocus)
			window.addEventListener('blur', updateFocus)
			document.addEventListener('visibilitychange', updateFocus)
			updateFocus()
		}
		targets++
		observer.observe(el)
	},
	unmounted(el: HTMLElement) {
		observer?.unobserve(el)
		if (--targets) return
		observer?.disconnect()
		observer = undefined
		window.removeEventListener('focus', updateFocus)
		window.removeEventListener('blur', updateFocus)
		document.removeEventListener('visibilitychange', updateFocus)
		document.documentElement.removeAttribute('data-window-active')
	},
}

export const effects = ['Natural', 'Rain', 'Snow', 'Off'] as const
export type Effect = (typeof effects)[number]
const effectKey = 'solara.scenery.effect'
const saved = readPreference(effectKey)
export const effect = ref<Effect>(effects.find((item) => item === saved) ?? 'Natural')
document.documentElement.dataset.sceneryEffect = effect.value

export function chooseEffect(value: Effect) {
	effect.value = value
	document.documentElement.dataset.sceneryEffect = value
	savePreference(effectKey, value)
}
