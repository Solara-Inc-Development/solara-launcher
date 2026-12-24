<script setup lang="ts">
import WeatherChoice from '@/features/home/WeatherChoice.vue'
import { CheckIcon } from '@modrinth/assets'
import { Toggle } from '@modrinth/ui'
import { sceneOptions, scenes, useScenery } from '@/features/home/scenes'
import { reducedMotion, setReducedMotion } from '@/features/home/motion'

const { current, choice } = useScenery()
</script>

<template>
	<section class="scene-settings">
		<h3>Home scenery</h3>
		<p>Local time follows your clock. Turn off background effects to hide the skyline and pause animated scenery.</p>
		<div class="swatches" role="group" aria-label="Home scenery">
			<button
				v-for="item in sceneOptions"
				:key="item.id"
				type="button"
				:aria-pressed="choice === item.id"
				@click="choice = item.id"
			>
				<img :src="scenes[item.id === 'auto' ? current : item.id]" alt="" />
				<CheckIcon v-if="choice === item.id" class="selected" />
				{{ item.label }}
			</button>
		</div>
		<WeatherChoice />
		<div class="motion-row">
			<div>
				<label for="reduce-motion">Reduce motion</label>
				<p>Skip interface animations. Your system preference still applies.</p>
			</div>
			<Toggle
				id="reduce-motion"
				:model-value="reducedMotion"
				@update:model-value="setReducedMotion"
			/>
		</div>
	</section>
</template>

<style scoped lang="scss">
.scene-settings {
	padding: 1rem;
	border-radius: 1rem;
	background: var(--solara-panel);
}
h3,
label {
	font-size: 0.95rem;
	font-weight: 730;
	margin: 0;
	color: var(--color-contrast);
}
p {
	margin: 0.3rem 0 0;
	font-size: 0.8rem;
	line-height: 1.4;
	color: var(--color-secondary);
}
.swatches {
	display: grid;
	grid-template-columns: repeat(auto-fit, minmax(min(5.35rem, 100%), 1fr));
	gap: 0.45rem;
	margin: 1rem 0;
	button {
		position: relative;
		overflow: hidden;
		padding: 0 0 0.5rem;
		color: var(--color-contrast);
		border: 2px solid transparent;
		background: var(--solara-chrome);
		font-size: 0.75rem;
		font-weight: 650;
		border-radius: 0.8rem;
		cursor: pointer;
		&:hover,
		&[aria-pressed='true'] {
			border-color: var(--color-brand);
		}
	}
	img {
		display: block;
		margin-bottom: 0.5rem;
		width: 100%;
		height: 3.4rem;
		object-fit: cover;
		object-position: right;
		image-rendering: pixelated;
	}
	.selected {
		position: absolute;
		top: 0.25rem;
		right: 0.25rem;
		border-radius: 50%;
		background: var(--color-brand);
		color: var(--color-accent-contrast);
		width: 1.1rem;
		height: 1.1rem;
		padding: 0.12rem;
	}
}
.motion-row {
	display: flex;
	justify-content: space-between;
	align-items: center;
	gap: 1rem;
	padding-top: 0.8rem;
	border-top: 1px solid var(--desk-line);
}
</style>
