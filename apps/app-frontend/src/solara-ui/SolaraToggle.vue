<template>
	<button
		:id="id"
		type="button"
		:role="indeterminate ? 'checkbox' : 'switch'"
		:aria-checked="indeterminate ? 'mixed' : Boolean(modelValue)"
		:disabled="disabled"
		class="group m-0 inline-flex shrink-0 touch-manipulation items-center rounded-full border border-solid border-surface-5 p-1 transition-colors duration-200"
		:class="[
			small ? 'h-5 !w-10' : 'h-6 !w-12',
			indeterminate || modelValue ? 'bg-brand' : 'bg-button-bg',
			disabled ? 'cursor-not-allowed opacity-50' : 'cursor-pointer',
		]"
		@click="onToggle"
	>
		<span
			class="rounded-full transition-transform duration-200"
			:class="[
				indeterminate
					? small
						? 'h-0.5 w-2.5 translate-x-[11px] bg-black/90'
						: 'h-0.5 w-3 translate-x-[14px] bg-black/90'
					: modelValue
						? small
							? 'size-3 translate-x-5 bg-black/90'
							: 'size-4 translate-x-6 bg-black/90'
						: small
							? 'size-3 translate-x-0 bg-gray'
							: 'size-4 translate-x-0 bg-gray',
			]"
		/>
	</button>
</template>

<script setup lang="ts">
const props = defineProps<{
	id?: string
	disabled?: boolean
	small?: boolean
	indeterminate?: boolean
}>()

const modelValue = defineModel<boolean>()

function onToggle() {
	if (!props.disabled) {
		modelValue.value = !modelValue.value
	}
}
</script>
