<template>
	<SolaraFullImage
		v-if="displaySrc && !failed"
		ref="imgComponent"
		class="sol-avatar shrink-0"
		:style="`--_size: ${cssSize}`"
		:class="{
			circle,
			detecting: padTransparentCorners && !hasDetectedCorners,
			'no-shadow': noShadow,
			padded: padTransparentCorners && hasTransparentCorners,
			raised,
			pixelated,
			'fade-in': fadeIn,
			'fade-in-pending': fadeIn && !imageLoaded,
		}"
		:src="displaySrc"
		:raw-src="rawSrc ?? (isCachedIcon ? src : undefined)"
		:crossorigin="isCachedIcon ? 'anonymous' : undefined"
		:alt="alt"
		:loading="loading"
		@load="onLoad"
		@error="onError"
	/>
	<span
		v-else-if="cachedPending"
		class="sol-avatar shrink-0 animate-pulse"
		:style="`--_size: ${cssSize}`"
		:class="{ circle, 'no-shadow': noShadow, raised }"
		aria-hidden="true"
	/>
	<svg
		v-else
		class="sol-avatar shrink-0"
		:style="`--_size: ${cssSize}${tint !== null ? `;--_tint:oklch(50% 75% ${tint})` : ''}`"
		:class="{ tint: tint !== null, circle, 'no-shadow': noShadow, raised }"
		fill-rule="evenodd"
		stroke-linecap="round"
		stroke-linejoin="round"
		stroke-miterlimit="1.5"
		clip-rule="evenodd"
		viewBox="0 0 104 104"
		aria-hidden="true"
	>
		<path fill="none" d="M0 0h103.4v103.4H0z" />
		<path
			fill="none"
			stroke="#9a9a9a"
			stroke-width="5"
			d="M51.7 92.5V51.7L16.4 31.3l35.3 20.4L87 31.3 51.7 11 16.4 31.3v40.8l35.3 20.4L87 72V31.3L51.7 11"
		/>
	</svg>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef, watch } from 'vue'

import { useCachedIcon } from './icon-cache'
import { useDebugLogger } from './logger'
import SolaraFullImage from './SolaraFullImage.vue'

const debug = useDebugLogger('SolaraAvatar')

const DETECTION_TIMEOUT_MS = 2000
const CORNER_SAMPLE_SIZE = 8

const SIZE_PRESETS: Record<string, string> = {
	xxs: '1.25rem',
	xs: '2.5rem',
	sm: '3rem',
	md: '6rem',
	lg: '9rem',
}

const props = withDefaults(
	defineProps<{
		src?: string | null
		rawSrc?: string | null
		alt?: string
		size?: string
		circle?: boolean
		noShadow?: boolean
		padTransparentCorners?: boolean
		loading?: 'eager' | 'lazy'
		raised?: boolean
		tintBy?: string | null
		cacheIcon?: boolean
	}>(),
	{
		src: null,
		rawSrc: null,
		alt: '',
		size: '2rem',
		circle: false,
		noShadow: false,
		padTransparentCorners: false,
		loading: 'eager',
		raised: false,
		tintBy: null,
		cacheIcon: false,
	},
)

const pixelated = ref(false)
const hasTransparentCorners = ref(false)
const hasDetectedCorners = ref(false)
const failed = ref(false)
const fadeIn = ref(false)
const imageLoaded = ref(false)

const imgComponent = useTemplateRef<InstanceType<typeof SolaraFullImage>>('imgComponent')
const img = computed(() => imgComponent.value?.img ?? null)

let detectionTimeout: number | undefined
let detectingSource: string | undefined

defineExpose({ failed })

const cssSize = computed(() => SIZE_PRESETS[props.size] ?? props.size)
const { src: cachedSrc, pending: cachedPending } = useCachedIcon(() =>
	props.cacheIcon ? props.src : null,
)
const displaySrc = computed(() => (props.cacheIcon ? cachedSrc.value : (props.src ?? undefined)))
const isCachedIcon = computed(
	() => props.cacheIcon && Boolean(displaySrc.value) && displaySrc.value !== props.src,
)

watch(
	cachedPending,
	(pending) => {
		if (pending) fadeIn.value = true
	},
	{ immediate: true },
)

watch(displaySrc, () => {
	clearDetectionTimeout()
	detectingSource = undefined
	failed.value = false
	imageLoaded.value = false
	hasTransparentCorners.value = false
	hasDetectedCorners.value = false
})

onMounted(() => {
	const image = img.value
	if (!image?.complete || hasDetectedCorners.value) return
	if (image.naturalWidth > 0) onLoad()
	else failed.value = true
})

onBeforeUnmount(clearDetectionTimeout)

function clearDetectionTimeout() {
	if (detectionTimeout !== undefined) {
		window.clearTimeout(detectionTimeout)
		detectionTimeout = undefined
	}
}

function onError(event: Event) {
	clearDetectionTimeout()
	detectingSource = undefined
	debug('Avatar image failed to load:', props.src, event)
	failed.value = true
}

function onLoad() {
	const image = img.value
	if (!image) return
	imageLoaded.value = true
	const source = image.currentSrc
	if (detectingSource === source) return

	pixelated.value = Boolean(image.naturalWidth && image.naturalWidth < 32)
	if (!props.padTransparentCorners) return

	detectingSource = source
	clearDetectionTimeout()

	if (isSameOriginOrData(source) || image.crossOrigin === 'anonymous') {
		const transparent = hasAllTransparentCorners(image)
		if (transparent !== null) {
			detectingSource = undefined
			hasTransparentCorners.value = transparent
			hasDetectedCorners.value = true
			return
		}
	}

	const probe = new Image()
	let done = false
	probe.crossOrigin = 'anonymous'
	probe.onload = () => {
		if (done || img.value?.currentSrc !== source) return
		done = true
		detectingSource = undefined
		clearDetectionTimeout()
		hasTransparentCorners.value = hasAllTransparentCorners(probe) ?? false
		hasDetectedCorners.value = true
	}
	probe.onerror = () => {
		if (done || img.value?.currentSrc !== source) return
		done = true
		detectingSource = undefined
		clearDetectionTimeout()
		hasDetectedCorners.value = true
	}
	detectionTimeout = window.setTimeout(() => {
		if (img.value?.currentSrc !== source) return
		done = true
		detectingSource = undefined
		detectionTimeout = undefined
		hasDetectedCorners.value = true
	}, DETECTION_TIMEOUT_MS)
	probe.src = source
}

function isSameOriginOrData(source: string): boolean {
	try {
		const url = new URL(source, window.location.href)
		return url.protocol === 'data:' || url.origin === window.location.origin
	} catch {
		return false
	}
}

function hasAllTransparentCorners(image: HTMLImageElement): boolean | null {
	if (image.naturalWidth < CORNER_SAMPLE_SIZE || image.naturalHeight < CORNER_SAMPLE_SIZE) {
		return false
	}
	const canvas = document.createElement('canvas')
	canvas.width = CORNER_SAMPLE_SIZE * 2
	canvas.height = CORNER_SAMPLE_SIZE * 2
	const ctx = canvas.getContext('2d', { willReadFrequently: true })
	if (!ctx) return false

	const right = image.naturalWidth - CORNER_SAMPLE_SIZE
	const bottom = image.naturalHeight - CORNER_SAMPLE_SIZE
	const sample = (sx: number, sy: number, dx: number, dy: number) =>
		ctx.drawImage(image, sx, sy, CORNER_SAMPLE_SIZE, CORNER_SAMPLE_SIZE, dx, dy, CORNER_SAMPLE_SIZE, CORNER_SAMPLE_SIZE)

	try {
		sample(0, 0, 0, 0)
		sample(right, 0, CORNER_SAMPLE_SIZE, 0)
		sample(0, bottom, 0, CORNER_SAMPLE_SIZE)
		sample(right, bottom, CORNER_SAMPLE_SIZE, CORNER_SAMPLE_SIZE)
		const data = ctx.getImageData(0, 0, canvas.width, canvas.height).data
		for (let a = 3; a < data.length; a += 4) {
			if (data[a] !== 0) return false
		}
		return true
	} catch {
		return null
	}
}

const tint = computed(() => {
	if (!props.tintBy) return null
	let h = 0
	for (let i = 0; i < props.tintBy.length; i++) {
		h = (h << 5) - h + props.tintBy.charCodeAt(i)
		h |= 0
	}
	return h % 360
})
</script>

<style lang="scss" scoped>
.sol-avatar {
	--_size: 2rem;

	outline: 1px solid rgb(255 255 255 / 15%);
	outline-offset: -1px;
	background-color: var(--color-button-bg);
	object-fit: contain;
	border-radius: calc(16 / 96 * var(--_override-size, var(--_size)));
	position: relative;
	height: var(--_override-size, var(--_size));
	width: var(--_override-size, var(--_size));
	min-height: var(--_override-size, var(--_size));
	min-width: var(--_override-size, var(--_size));

	&.circle {
		border-radius: 50%;
	}

	&:not(.no-shadow) {
		box-shadow: var(--shadow-card);
	}

	&.no-shadow {
		box-shadow: none;
	}

	&.pixelated {
		image-rendering: pixelated;
	}

	&.fade-in {
		transition: opacity 0.2s ease-out;
	}

	&.fade-in-pending {
		opacity: 0;
	}

	&.detecting {
		visibility: hidden;
	}

	&.padded {
		padding: calc(6 / 96 * var(--_override-size, var(--_size)));
	}

	&.raised {
		background-color: var(--color-raised-bg);
	}

	&.tint {
		background-color: color-mix(in oklch, var(--color-button-bg) 100%, var(--_tint) 5%);
	}
}
</style>
