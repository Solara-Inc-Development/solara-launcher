<script setup lang="ts">
import { computed, ref } from 'vue'

import type { ButtonProps } from './button-types'
import SolaraButtonFrame from './SolaraButtonFrame.vue'

const props = withDefaults(defineProps<ButtonProps>(), {
	type: 'base',
	size: 'md',
	nativeType: 'button',
	disabled: false,
	loading: false,
})

const frame = ref<InstanceType<typeof SolaraButtonFrame> | null>(null)
const element = computed(() => frame.value?.element ?? null)

defineExpose({ element })
</script>

<template>
	<SolaraButtonFrame
		ref="frame"
		as="button"
		:type="props.type"
		:color="props.color"
		:size="props.size"
		:interaction="props.interaction"
		:native-type="props.nativeType"
		:disabled="props.disabled || props.loading"
		:aria-busy="props.loading || undefined"
	>
		<slot />
	</SolaraButtonFrame>
</template>
