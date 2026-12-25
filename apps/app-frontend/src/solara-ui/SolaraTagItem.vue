<template>
	<button
		v-if="action"
		type="button"
		:class="[pillClass, 'cursor-pointer transition-transform hover:underline active:scale-95']"
		@click="action"
	>
		<slot />
	</button>
	<span v-else :class="pillClass">
		<slot />
	</span>
</template>

<script setup lang="ts">
defineProps<{
	action?: (event: MouseEvent) => void
}>()

const pillClass =
	'inline-flex items-center gap-1 whitespace-nowrap rounded-full border border-solid border-[var(--_bg-color,var(--surface-5))] bg-[var(--_bg-color,var(--color-button-bg))] px-2 py-1 text-sm font-normal leading-none text-[var(--_color,var(--color-secondary))] [&>svg]:size-4 [&>svg]:shrink-0'
</script>
