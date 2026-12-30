<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'

import { injectLoadingState, type LoadingStateProvider } from './loading-state'

const props = withDefaults(
	defineProps<{
		height?: number
		color?: string
		duration?: number
		throttle?: number
		position?: 'fixed' | 'absolute'
		offsetTop?: string
		offsetLeft?: string
		offsetRight?: string
	}>(),
	{
		height: 2,
		color: 'var(--loading-bar-gradient)',
		duration: 1000,
		throttle: 0,
		position: 'fixed',
		offsetTop: '0',
		offsetLeft: '0',
		offsetRight: '0',
	},
)

const loadingState = injectLoadingState(null as unknown as LoadingStateProvider)

const progress = ref(0)
const isVisible = ref(false)
const step = computed(() => 10000 / props.duration)

let timer: ReturnType<typeof setInterval> | null = null
let throttleTimer: ReturnType<typeof setTimeout> | null = null
let hideTimer: ReturnType<typeof setTimeout> | null = null
let resetTimer: ReturnType<typeof setTimeout> | null = null

function clearTimers() {
	if (timer) clearInterval(timer)
	if (throttleTimer) clearTimeout(throttleTimer)
	if (hideTimer) clearTimeout(hideTimer)
	if (resetTimer) clearTimeout(resetTimer)
	timer = null
	throttleTimer = null
	hideTimer = null
	resetTimer = null
}

function runProgress() {
	if (typeof window === 'undefined') return
	timer = setInterval(() => {
		progress.value = Math.min(100, progress.value + step.value)
	}, 100)
}

function start() {
	clearTimers()
	progress.value = 0
	if (props.throttle && typeof window !== 'undefined') {
		throttleTimer = setTimeout(() => {
			isVisible.value = true
			runProgress()
		}, props.throttle)
	} else {
		isVisible.value = true
		runProgress()
	}
}

function finish() {
	progress.value = 100
	clearTimers()
	if (typeof window === 'undefined') {
		isVisible.value = false
		progress.value = 0
		return
	}
	hideTimer = setTimeout(() => {
		isVisible.value = false
		resetTimer = setTimeout(() => {
			progress.value = 0
		}, 400)
	}, 500)
}

if (loadingState) {
	watch(
		() => loadingState.pending.value && loadingState.barEnabled.value,
		(active) => {
			if (active) start()
			else finish()
		},
		{ immediate: true },
	)
}

onBeforeUnmount(clearTimers)
</script>

<template>
	<div
		class="solara-loading-bar"
		:style="{
			position: props.position,
			top: props.offsetTop,
			right: props.offsetRight,
			left: props.offsetLeft,
			pointerEvents: 'none',
			width: `${progress}%`,
			height: `${isVisible ? props.height : 0}px`,
			borderRadius: `${props.height}px`,
			background: props.color,
			backgroundSize: `${(100 / Math.max(progress, 0.01)) * 100}% auto`,
			opacity: isVisible ? 1 : 0,
			transition: 'width 0.1s ease-in-out, height 0.1s ease-out, opacity 0.4s',
		}"
	/>
</template>

<style lang="scss" scoped>
.solara-loading-bar {
	z-index: 999999;

	&::before {
		content: '';
		position: absolute;
		inset: 0;
		width: 100%;
		background-image: radial-gradient(80% 100% at 20% 0%, var(--color-brand) 0%, transparent 80%);
		opacity: 0.1;
		z-index: -1;
		pointer-events: none;
	}
}
</style>
