<template>
	<button
		type="button"
		role="checkbox"
		:aria-label="description || label || undefined"
		:aria-checked="indeterminate ? 'mixed' : modelValue"
		:disabled="disabled"
		class="group m-0 flex items-center gap-3 border-none bg-transparent p-0 text-left text-contrast outline-offset-4"
		:class="disabled ? 'cursor-not-allowed opacity-50' : 'cursor-pointer hover:brightness-110'"
		@click="onToggle"
	>
		<span
			class="flex size-5 shrink-0 items-center justify-center rounded-md border border-solid"
			:class="
				modelValue || indeterminate
					? 'border-button-border bg-brand text-brand-inverted'
					: 'border-surface-5 bg-surface-2 text-primary'
			"
		>
			<svg
				v-if="indeterminate"
				viewBox="0 0 24 24"
				class="size-3.5"
				fill="none"
				stroke="currentColor"
				stroke-width="3"
				stroke-linecap="round"
				aria-hidden="true"
			>
				<path d="M5 12h14" />
			</svg>
			<svg
				v-else-if="modelValue"
				viewBox="0 0 24 24"
				class="size-3.5"
				fill="none"
				stroke="currentColor"
				stroke-width="3"
				stroke-linecap="round"
				stroke-linejoin="round"
				aria-hidden="true"
			>
				<path d="M20 6 9 17l-5-5" />
			</svg>
		</span>
		<span v-if="label" :class="labelClass" aria-hidden="true">{{ label }}</span>
		<slot v-else />
	</button>
</template>

<script setup lang="ts">
import type { HTMLAttributes } from 'vue'

const emit = defineEmits<{
	'update:modelValue': [modelValue: boolean, event?: MouseEvent]
}>()

const props = withDefaults(
	defineProps<{
		label?: string
		labelClass?: HTMLAttributes['class']
		disabled?: boolean
		description?: string
		modelValue: boolean
		indeterminate?: boolean
	}>(),
	{
		label: '',
		labelClass: '',
		disabled: false,
		description: '',
		modelValue: false,
		indeterminate: false,
	},
)

function onToggle(event: MouseEvent) {
	if (!props.disabled) {
		emit('update:modelValue', !props.modelValue, event)
	}
}
</script>
