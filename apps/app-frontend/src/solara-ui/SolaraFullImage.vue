<template>
	<img
		ref="img"
		:src="src"
		v-bind="$attrs"
		@contextmenu="onContextMenu"
		@pointerdown="onPointerDown"
	/>
</template>

<script setup lang="ts">
import { useTemplateRef } from 'vue'

defineOptions({ inheritAttrs: false })

const props = defineProps<{
	src?: string | null
	rawSrc?: string | null
}>()

const img = useTemplateRef<HTMLImageElement>('img')

defineExpose({ img })

function swapTemporarily(
	el: HTMLImageElement,
	fullUrl: string,
	events: Array<{ target: EventTarget; type: string; capture?: boolean }>,
) {
	const original = el.src
	if (original === fullUrl) return
	el.src = fullUrl

	let reverted = false
	const restore = () => {
		if (reverted) return
		reverted = true
		el.src = original
		for (const item of events) {
			item.target.removeEventListener(item.type, restore, item.capture)
		}
	}

	for (const item of events) {
		item.target.addEventListener(item.type, restore, item.capture)
	}
}

function onContextMenu(event: MouseEvent) {
	if (!props.rawSrc) return
	swapTemporarily(event.currentTarget as HTMLImageElement, props.rawSrc, [
		{ target: window, type: 'focus' },
		{ target: window, type: 'pointerdown', capture: true },
		{ target: window, type: 'keydown', capture: true },
		{ target: window, type: 'pointermove', capture: true },
		{ target: window, type: 'wheel', capture: true },
		{ target: window, type: 'touchstart', capture: true },
	])
}

function onPointerDown(event: PointerEvent) {
	if (!props.rawSrc || event.button !== 0) return
	swapTemporarily(event.currentTarget as HTMLImageElement, props.rawSrc, [
		{ target: window, type: 'pointerup', capture: true },
		{ target: event.currentTarget as HTMLImageElement, type: 'dragend' },
	])
}
</script>
