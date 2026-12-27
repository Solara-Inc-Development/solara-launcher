import { nextTick, onUnmounted, type Ref, ref, watchEffect } from 'vue'

export interface ScrollIndicatorOptions {
	watchContent?: boolean
	debounceMs?: number
	tolerance?: number
	debug?: boolean
}

export interface ScrollIndicator {
	showTopFade: Ref<boolean>
	showBottomFade: Ref<boolean>
	checkScrollState: () => void
	forceCheck: () => void
}

/**
 * Independent scroll-edge fade detector for Solara Launcher viewports.
 */
export function useScrollIndicator(
	containerRef: Ref<HTMLElement | null>,
	options: ScrollIndicatorOptions = {},
): ScrollIndicator {
	const { watchContent = true, debounceMs = 0, tolerance = 1 } = options

	const showTopFade = ref(false)
	const showBottomFade = ref(false)

	let resizeObserver: ResizeObserver | null = null
	let mutationObserver: MutationObserver | null = null
	let rafId: number | null = null
	let debounceTimer: number | null = null

	const update = () => {
		const container = containerRef.value
		if (!container) {
			showTopFade.value = false
			showBottomFade.value = false
			return
		}
		if (rafId !== null) cancelAnimationFrame(rafId)
		rafId = requestAnimationFrame(() => {
			rafId = null
			const { scrollTop, scrollHeight, clientHeight } = container
			if (scrollHeight <= clientHeight + tolerance) {
				showTopFade.value = false
				showBottomFade.value = false
				return
			}
			showTopFade.value = scrollTop > tolerance
			showBottomFade.value = scrollTop < scrollHeight - clientHeight - tolerance
		})
	}

	const checkScrollState = () => {
		if (debounceTimer !== null) clearTimeout(debounceTimer)
		debounceTimer = window.setTimeout(() => {
			debounceTimer = null
			update()
		}, debounceMs)
	}

	const forceCheck = () => {
		if (debounceTimer !== null) {
			clearTimeout(debounceTimer)
			debounceTimer = null
		}
		update()
	}

	watchEffect((onCleanup) => {
		const container = containerRef.value
		if (!container) return

		nextTick(forceCheck)

		resizeObserver = new ResizeObserver(checkScrollState)
		resizeObserver.observe(container)

		if (watchContent) {
			mutationObserver = new MutationObserver(checkScrollState)
			mutationObserver.observe(container, {
				childList: true,
				subtree: true,
				characterData: true,
				attributes: false,
			})
		}

		container.addEventListener('scroll', checkScrollState, { passive: true })
		window.addEventListener('resize', checkScrollState, { passive: true })

		onCleanup(() => {
			if (debounceTimer !== null) {
				clearTimeout(debounceTimer)
				debounceTimer = null
			}
			if (rafId !== null) {
				cancelAnimationFrame(rafId)
				rafId = null
			}
			resizeObserver?.disconnect()
			resizeObserver = null
			mutationObserver?.disconnect()
			mutationObserver = null
			container.removeEventListener('scroll', checkScrollState)
			window.removeEventListener('resize', checkScrollState)
		})
	})

	onUnmounted(() => {
		if (debounceTimer !== null) clearTimeout(debounceTimer)
		if (rafId !== null) cancelAnimationFrame(rafId)
	})

	return { showTopFade, showBottomFade, checkScrollState, forceCheck }
}
