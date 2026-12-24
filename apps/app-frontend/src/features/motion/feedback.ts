import { watch } from 'vue'

import { reducedMotion } from '@/features/home/motion'

const rails = [
	['.solara-nav-btn', '.app-grid-navbar'],
	['.solara-app-settings-tab', '.solara-app-settings-nav'],
	['.solara-settings-nav-item', '.solara-settings-sidebar'],
	['.solara-instance-tabs a', '.solara-instance-tabs'],
	['.solara-dl-tab', '.solara-dl-tabs'],
	['.weather-choice button', '.weather-choice'],
	['.shelf-filters button', '.shelf-filters'],
	['.loader-filters button', '.loader-filters'],
] as const
const selected = [
	'.router-link-active',
	'.is-active',
	'.solara-settings-nav-active',
	'[aria-current="page"]',
	'[aria-selected="true"]',
	'[aria-pressed="true"]',
].join(',')

// Decorations live outside scrolling lists, and never receive input or take focus.
// At most one moving selection and one click accent, even during rapid key presses.
export function installFeedback() {
	const preference = matchMedia('(prefers-reduced-motion: reduce)')
	const running = new Map<string, Animation>()
	function clear() {
		for (const animation of running.values()) animation.cancel()
		running.clear()
	}
	function play(id: string, target: Element, frames: Keyframe[], duration: number, remove = false) {
		running.get(id)?.cancel()
		const animation = target.animate(frames, {
			id: 'solara-' + id,
			duration,
			easing: 'cubic-bezier(.18,.78,.28,1)',
		})
		running.set(id, animation)
		const finish = () => {
			if (remove) target.remove()
			if (running.get(id) === animation) running.delete(id)
		}
		animation.finished.then(finish, finish)
	}
	function accent(className: string, x: number, y: number) {
		const mark = document.createElement('span')
		mark.className = className
		mark.setAttribute('aria-hidden', 'true')
		mark.style.left = x + 'px'
		mark.style.top = y + 'px'
		document.body.append(mark)
		return mark
	}
	function click(event: MouseEvent) {
		if (reducedMotion.value || preference.matches || document.hidden || event.button !== 0) return
		if (!(event.target instanceof Element)) return
		const button = event.target.closest(
			'button, a[href], [role="switch"], [role="tab"], [role="menuitem"]',
		)
		if (
			!button ||
			button.closest(':disabled, [aria-disabled="true"], [inert], .window-controls, .motion-row')
		)
			return

		const icon = button.querySelector(':scope > svg:not(.animate-spin)')
		if (icon)
			play(
				'press',
				icon,
				[
					{ scale: '0.78', rotate: '-9deg' },
					{ scale: '1.16', rotate: '4deg', offset: 0.46 },
					{ scale: '1', rotate: '0deg' },
				],
				340,
			)

		// Top-layer dialogs already have their own backdrop and coordinate space.
		if (button.closest('dialog[open]')) return
		const rail = rails.find(([selector]) => button.matches(selector))
		if (rail) {
			const [item, group] = rail
			const previous = button.closest(group)?.querySelector(item + ':is(' + selected + ')')
			if (!previous || previous === button) return
			const from = previous.getBoundingClientRect()
			const to = button.getBoundingClientRect()
			if (!from.width || !to.width) return
			const vertical = Math.abs(from.top - to.top) > Math.abs(from.left - to.left)
			const mark = accent(
				'solara-travel',
				vertical ? to.left : to.left + to.width / 2,
				vertical ? to.top + to.height / 2 : to.bottom - 3,
			)
			const offset = vertical
				? '0 ' + (from.top + from.height / 2 - to.top - to.height / 2) + 'px'
				: from.left + from.width / 2 - to.left - to.width / 2 + 'px 0'
			if (vertical) mark.classList.add('vertical')
			play(
				'travel',
				mark,
				[
					{ translate: offset, opacity: 0.65 },
					{ scale: vertical ? '1 2' : '2 1', opacity: 1, offset: 0.42 },
					{ translate: '0 0', scale: '1', opacity: 0 },
				],
				350,
				true,
			)
			return
		}

		if (
			!button.matches(
				'.play-main, .quick-play, .landscape, .library-art, .card-actions button, .quick-star, [aria-pressed], [role=switch], .solara-launchpad-tile, .scene-button, .solara-setup-card, .library-action button, .tool',
			)
		)
			return
		const rect = button.getBoundingClientRect()
		const mark = accent(
			'solara-pixel-pop',
			event.detail ? event.clientX : rect.left + rect.width / 2,
			event.detail ? event.clientY : rect.top + rect.height / 2,
		)
		play(
			'burst',
			mark,
			[
				{ transform: 'scale(.18) rotate(-20deg)', opacity: 1 },
				{ transform: 'scale(1) rotate(0)', opacity: 1, offset: 0.5 },
				{ transform: 'scale(1.45) rotate(12deg)', opacity: 0 },
			],
			410,
			true,
		)
	}

	const stop = watch(reducedMotion, clear, { flush: 'sync' })
	document.addEventListener('click', click, true)
	document.addEventListener('visibilitychange', clear)
	window.addEventListener('blur', clear)
	preference.addEventListener('change', clear)
	return () => {
		stop()
		clear()
		document.removeEventListener('click', click, true)
		document.removeEventListener('visibilitychange', clear)
		window.removeEventListener('blur', clear)
		preference.removeEventListener('change', clear)
	}
}
