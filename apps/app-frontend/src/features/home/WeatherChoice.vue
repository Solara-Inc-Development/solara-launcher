<script setup lang="ts">
import { chooseEffect, effect, effects, reducedMotion } from './motion'
</script>

<template>
	<div class="weather-choice">
		<span>Background effects</span>
		<div role="group" aria-label="Background effects">
			<button
				v-for="item in effects"
				:key="item"
				type="button"
				:aria-pressed="item === effect"
				@click="chooseEffect(item)"
			>
				{{ item }}
			</button>
		</div>
		<small :class="{ reduced: reducedMotion }">Effects are paused by reduced motion.</small>
	</div>
</template>

<style scoped lang="scss">
.weather-choice {
	font-size: 0.82rem;
	font-weight: 700;
	color: var(--color-contrast);
	margin-bottom: 0.9rem;
	div {
		display: flex;
		background-color: var(--solara-chrome);
		padding: 0.25rem;
		gap: 0.2rem;
		border-radius: 0.75rem;
		margin-top: 0.5rem;
	}
	button {
		flex: 1;
		border-radius: 0.52rem;
		border: 0;
		padding: 0.5rem 0.3rem;
		cursor: pointer;
		font: inherit;
		background: transparent;
		color: var(--color-secondary);
		&:hover {
			background: var(--desk-wash);
			color: var(--color-contrast);
		}
		&[aria-pressed='true'] {
			background: var(--color-brand);
			color: var(--color-accent-contrast);
		}
	}
	small {
		display: none;
		color: var(--color-secondary);
		font-weight: 500;
		padding-top: 0.4rem;
		&.reduced {
			display: block;
		}
		@media (prefers-reduced-motion: reduce) {
			display: block;
		}
	}
}
</style>
