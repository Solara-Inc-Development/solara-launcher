<script setup lang="ts">
import { computed } from 'vue'
import { RouterLink } from 'vue-router'

import type {
	ButtonColor,
	ButtonInteraction,
	ButtonLinkDestination,
	ButtonSize,
	ButtonType,
} from './button-types'
import SolaraButtonFrame from './SolaraButtonFrame.vue'

type ButtonLinkProps = ButtonLinkDestination & {
	type?: ButtonType
	color?: ButtonColor
	size?: ButtonSize
	interaction?: ButtonInteraction
	target?: string
	rel?: string
	download?: string | boolean
	disabled?: boolean
}

const props = withDefaults(defineProps<ButtonLinkProps>(), {
	type: 'base',
	size: 'md',
	target: undefined,
	rel: undefined,
	download: undefined,
	disabled: false,
})

const useRouterLink = computed(() => props.to !== undefined && !props.disabled)
const tag = computed(() => (useRouterLink.value ? RouterLink : 'a'))
const resolvedRel = computed(() => {
	if (props.rel) return props.rel
	return props.target === '_blank' ? 'noopener noreferrer' : undefined
})

const destinationAttrs = computed(() =>
	useRouterLink.value ? { to: props.to } : !props.disabled ? { href: props.href } : {},
)

function onClick(event: MouseEvent) {
	if (!props.disabled) return
	event.preventDefault()
	event.stopImmediatePropagation()
}
</script>

<template>
	<SolaraButtonFrame
		:as="tag"
		:type="props.type"
		:color="props.color"
		:size="props.size"
		:interaction="props.interaction"
		v-bind="destinationAttrs"
		:target="props.target"
		:rel="resolvedRel"
		:download="!props.disabled ? props.download : undefined"
		:aria-disabled="props.disabled || undefined"
		:role="props.disabled ? 'link' : undefined"
		:tabindex="props.disabled ? -1 : undefined"
		@click="onClick"
	>
		<slot />
	</SolaraButtonFrame>
</template>
