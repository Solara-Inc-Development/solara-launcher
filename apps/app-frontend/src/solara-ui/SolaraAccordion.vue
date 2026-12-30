<template>
	<div v-bind="$attrs">
		<div v-if="divider && (!!slots.title || !!slots.button)" class="mb-4 flex items-center gap-4">
			<button
				type="button"
				:class="
					buttonClass ??
					'group m-0 flex cursor-pointer items-center gap-1 border-none bg-transparent p-0'
				"
				@click="toggle"
			>
				<slot name="button" :open="isOpen">
					<div
						class="flex items-center gap-1 whitespace-nowrap text-primary transition-colors group-hover:text-contrast"
					>
						<slot name="title" :open="isOpen" />
						<svg
							v-if="!forceOpen"
							viewBox="0 0 24 24"
							class="size-5 shrink-0 text-secondary transition-transform duration-300 group-hover:text-primary"
							:class="{ 'rotate-180': isOpen }"
							fill="none"
							stroke="currentColor"
							stroke-width="2"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<path d="M6 9l6 6 6-6" />
						</svg>
					</div>
				</slot>
			</button>
			<hr class="h-px w-full border-none bg-divider" aria-hidden="true" />
		</div>
		<button
			v-else-if="!!slots.title || !!slots.button"
			type="button"
			:class="buttonClass ?? 'm-0 flex flex-col gap-2 border-none bg-transparent p-0'"
			@click="toggle"
		>
			<slot name="button" :open="isOpen">
				<div class="flex w-full items-center gap-1 text-contrast">
					<slot name="title" :open="isOpen" />
					<svg
						v-if="!forceOpen"
						viewBox="0 0 24 24"
						class="ml-auto size-5 shrink-0 text-contrast transition-transform duration-300"
						:class="{ 'rotate-180': isOpen }"
						fill="none"
						stroke="currentColor"
						stroke-width="2"
						stroke-linecap="round"
						stroke-linejoin="round"
						aria-hidden="true"
					>
						<path d="M6 9l6 6 6-6" />
					</svg>
				</div>
			</slot>
			<slot name="summary" />
		</button>
		<div
			class="sol-accordion-panel"
			:class="{ open: isOpen, 'overflow-visible': overflowVisible && showOverflow }"
			@transitionend="onTransitionEnd"
		>
			<div>
				<div :class="contentClass ?? ''" :inert="!isOpen">
					<slot />
				</div>
			</div>
		</div>
	</div>
</template>

<script setup lang="ts">
import { computed, ref, useSlots, watch } from 'vue'

const props = withDefaults(
	defineProps<{
		openByDefault?: boolean
		type?: 'standard' | 'outlined' | 'transparent'
		buttonClass?: string
		contentClass?: string
		titleWrapperClass?: string
		forceOpen?: boolean
		overflowVisible?: boolean
		divider?: boolean
	}>(),
	{
		type: 'standard',
		openByDefault: false,
		forceOpen: false,
		overflowVisible: false,
		divider: false,
	},
)

const emit = defineEmits(['onOpen', 'onClose'])
const slots = useSlots()

const toggledOpen = ref(props.openByDefault)
const isOpen = computed(() => toggledOpen.value || props.forceOpen)
const showOverflow = ref(props.openByDefault)

watch(
	() => props.openByDefault,
	(next) => {
		if (!next) showOverflow.value = false
		if (next !== toggledOpen.value) toggledOpen.value = next
	},
	{ immediate: true },
)

function open() {
	toggledOpen.value = true
	emit('onOpen')
}

function close() {
	showOverflow.value = false
	toggledOpen.value = false
	emit('onClose')
}

function toggle() {
	if (props.forceOpen) return
	if (toggledOpen.value) close()
	else open()
}

function onTransitionEnd() {
	if (isOpen.value) showOverflow.value = true
}

defineExpose({ open, close, isOpen: toggledOpen })
defineOptions({ inheritAttrs: false })
</script>

<style scoped>
.sol-accordion-panel {
	display: grid;
	grid-template-rows: 0fr;
	transition: grid-template-rows 0.3s ease-in-out;
}

@media (prefers-reduced-motion: reduce) {
	.sol-accordion-panel {
		transition: none !important;
	}
}

.sol-accordion-panel.open {
	grid-template-rows: 1fr;
}

.sol-accordion-panel > div {
	overflow: hidden;
}

.sol-accordion-panel.overflow-visible > div {
	overflow: visible;
}
</style>
