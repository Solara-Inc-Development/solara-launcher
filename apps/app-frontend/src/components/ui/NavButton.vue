<template>
	<component
		:is="isLink ? RouterLink : 'button'"
		:to="isLink ? to : undefined"
		:type="isLink ? undefined : 'button'"
		v-bind="$attrs"
		:disabled="isLink ? undefined : disabled"
		:active-class="isLink && isSubpage ? '' : undefined"
		:aria-label="label"
		data-tauri-drag-region-exclude
		:class="[
			'nav-button solara-nav-btn size-10 rounded-xl flex items-center justify-center cursor-pointer select-none transition-colors duration-150',
			variant === 'cta' ? 'solara-nav-cta' : 'solara-nav-default',
			{
				'router-link-active': (isPrimary && isPrimary(route)) || highlightOverride,
				'subpage-active': isSubpage && isSubpage(route) && !(isPrimary && isPrimary(route)),
				'opacity-35 !cursor-not-allowed pointer-events-none': disabled,
			},
		]"
		@click="onClick"
	>
		<slot />
		<span v-if="label" class="nav-label truncate">{{ label }}</span>
	</component>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { RouteLocationNormalizedLoaded } from 'vue-router'
import { RouterLink, useRoute } from 'vue-router'

const route = useRoute()

type RouteFunction = (route: RouteLocationNormalizedLoaded) => boolean

const props = withDefaults(
	defineProps<{
		to: (() => void) | string
		label?: string
		isPrimary?: RouteFunction
		isSubpage?: RouteFunction
		highlightOverride?: boolean
		disabled?: boolean
		variant?: 'default' | 'cta'
	}>(),
	{
		disabled: false,
		variant: 'default',
	},
)

const isLink = computed(() => typeof props.to === 'string')

function onClick() {
	if (props.disabled) return
	if (typeof props.to === 'function') {
		props.to()
	}
}

defineOptions({
	inheritAttrs: false,
})
</script>

<style lang="scss" scoped>
.solara-nav-btn {
	position: relative;
	border: 0;
	background: transparent;
	text-decoration: none;

	:deep(svg) {
		width: 1.2rem;
		height: 1.2rem;
		flex-shrink: 0;
	}
}

.nav-label { display: none; }

@media (min-width: 1150px) {
	.solara-nav-btn:has(.nav-label) {
		width: 100%;
		padding: 0 .75rem;
		gap: .75rem;
		justify-content: flex-start;
		font-size: .875rem;
		font-weight: 650;
		.nav-label { display: block; }
		&.quick-instance-item { padding: 0 .45rem; font-size: .8rem; gap: .65rem; }
	}
}

@media (prefers-reduced-motion: no-preference) {
	.solara-nav-btn {
		:deep(svg) { transition: transform 190ms cubic-bezier(.17,.82,.3,1.45); }
		&:hover :deep(svg) { transform: scale(1.1) rotate(-6deg); }
		&.solara-nav-cta:hover :deep(svg) { transform: rotate(90deg); }
		&.router-link-active::before {
			position: absolute;
			content: '';
			width: 3px;
			height: 1.25rem;
			border-radius: 3px;
			background: currentColor;
			left: 0;
			animation: mark 250ms ease-out;
		}
	}
	@keyframes mark { from { transform: scaleY(.1); } }
}

.solara-nav-default {
	color: var(--color-secondary);

	&:hover:not(.router-link-active) {
		color: var(--color-contrast);
		background-color: color-mix(in srgb, var(--color-contrast) 7%, transparent);
	}

	&:active {
		transform: scale(0.96);
	}
}

.solara-nav-default.router-link-active {
	color: var(--color-brand);
	background-color: color-mix(in srgb, var(--color-brand) 14%, transparent);
}

.solara-nav-default.subpage-active {
	color: var(--color-contrast);
	background-color: color-mix(in srgb, var(--color-contrast) 8%, transparent);
}

.solara-nav-cta {
	color: var(--color-brand);
	background-color: color-mix(in srgb, var(--color-brand) 11%, transparent);
	border: 1px solid color-mix(in srgb, var(--color-brand) 36%, transparent);

	&:hover {
		color: var(--color-brand);
		background-color: color-mix(in srgb, var(--color-brand) 20%, transparent);
		border-color: color-mix(in srgb, var(--color-brand) 65%, transparent);
	}

	&:active {
		transform: scale(0.96);
	}
}
</style>
