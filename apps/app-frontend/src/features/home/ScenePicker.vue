<script setup lang="ts">
import { CheckIcon, ImageIcon } from '@modrinth/assets'
import { ref } from 'vue'

import LivingScene from './LivingScene.vue'
import WeatherChoice from './WeatherChoice.vue'
import { sceneOptions, scenes, useScenery } from './scenes'

const { scene, current, choice } = useScenery()
const menu = ref<HTMLDivElement>()
const trigger = ref<HTMLButtonElement>()
const opened = ref(false)

function choose(id: (typeof sceneOptions)[number]['id']) {
	choice.value = id
	menu.value?.hidePopover()
	trigger.value?.focus()
}
</script>

<template>
	<div v-landscape-motion class="world-art" aria-hidden="true">
		<Transition name="sky">
			<img :key="scene" alt="" :src="scenes[scene]" :class="{ pixel: scene !== 'lookout' }" />
		</Transition>
		<LivingScene :key="'weather-' + scene" :scene="scene" />
		<div v-if="scene !== 'lookout'" :key="'lights-' + scene" class="lights">
			<span v-if="scene === 'night'" class="meteor" />
			<i v-for="n in 8" :key="n" :style="{ '--n': n }" />
		</div>
	</div>
	<button
		ref="trigger"
		type="button"
		class="scene-button"
		popovertarget="home-scenes"
		aria-label="Change scenery"
		:aria-expanded="opened"
		title="Change scenery"
	>
		<ImageIcon class="size-4" />
	</button>
	<div
		id="home-scenes"
		ref="menu"
		popover
		class="scene-list"
		@toggle="opened = menu?.matches(':popover-open') ?? false"
	>
		<h3>Home scenery</h3>
		<button
			v-for="item in sceneOptions"
			:key="item.id"
			type="button"
			:aria-pressed="choice === item.id"
			@click="choose(item.id)"
		>
			<img :src="scenes[item.id === 'auto' ? current : item.id]" alt="" />
			<span
				>{{ item.label }}<small v-if="item.id === 'auto'">Changes throughout the day</small></span
			>
			<CheckIcon v-if="choice === item.id" class="ml-auto size-4 text-brand" />
		</button>
		<WeatherChoice class="picker-weather" />
	</div>
</template>

<style scoped lang="scss">
.world-art {
	position: absolute;
	inset: 0;
	z-index: -1;
	border-radius: inherit;
	overflow: hidden;
	background: #192544;
	img {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: 73% center;
	}
	.pixel {
		image-rendering: pixelated;
	}
	&::after {
		content: '';
		position: absolute;
		inset: 0;
		background:
			linear-gradient(90deg, #061124c9, #09143280 30%, transparent 62%),
			linear-gradient(0deg, #061023a1, transparent 46%);
		box-shadow: inset 0 0 0 1px #fff1;
		border-radius: inherit;
	}
}
.scene-button {
	position: absolute;
	top: 1.15rem;
	right: 1.15rem;
	width: 2.25rem;
	height: 2.25rem;
	background: #09162abc;
	color: white;
	border: 1px solid #ffffff47;
	display: grid;
	place-items: center;
	border-radius: 0.7rem;
	anchor-name: --scene-picker;
	cursor: pointer;
	&:hover,
	&[aria-expanded='true'] {
		background: #122238;
	}
}
.scene-list {
	position: fixed;
	inset: 8rem 2rem auto auto;
	margin: 0;
	width: 19rem;
	max-height: calc(100vh - 10rem);
	overflow-y: auto;
	.picker-weather {
		border-top: 1px solid var(--desk-line);
		padding: 0.8rem 0.45rem 0;
		margin: 0.4rem 0 0.2rem;
	}
	background: var(--color-bg-raised, var(--surface-2));
	color: var(--color-contrast);
	border: 1px solid var(--surface-5);
	border-radius: 1rem;
	padding: 0.55rem;
	box-shadow: 0 10px 48px #0005;
	h3 {
		margin: 0.45rem 0.6rem 0.8rem;
		font-size: 0.95rem;
	}
	> button {
		display: flex;
		align-items: center;
		width: 100%;
		background: transparent;
		color: inherit;
		gap: 0.75rem;
		border: none;
		border-radius: 0.65rem;
		padding: 0.5rem;
		font-weight: 650;
		text-align: left;
		cursor: pointer;
		&:hover {
			background: var(--surface-4);
		}
		&[aria-pressed='true'] {
			background: color-mix(in srgb, var(--color-brand) 12%, transparent);
		}
	}
	img {
		width: 3.5rem;
		height: 2.2rem;
		object-fit: cover;
		object-position: 82% 50%;
		border-radius: 0.35rem;
	}
	small {
		display: block;
		margin-top: 0.15rem;
		color: var(--color-secondary);
		font-weight: normal;
	}
}
@supports (position-anchor: --scene-picker) {
	.scene-list {
		position-anchor: --scene-picker;
		inset: calc(anchor(bottom) + 0.45rem) anchor(right) auto auto;
	}
}
@media (prefers-reduced-motion: no-preference) {
	.sky-enter-active {
		transition: opacity 0.4s ease;
	}
	.sky-enter-from {
		opacity: 0;
	}
	.sky-leave-active {
		transition: opacity 0.5s ease;
	}
	.sky-leave-to {
		opacity: 0;
	}
	.scene-list:popover-open {
		animation: unfold 0.22s ease-out;
		transform-origin: top right;
	}
	@keyframes unfold {
		from {
			transform: translateY(-5px) scale(0.97);
			opacity: 0;
		}
	}
	.meteor {
		position: absolute;
		left: 65%;
		top: 0;
		width: 3px;
		height: 3px;
		background: #fff;
		box-shadow:
			3px -2px #effaff,
			6px -4px #ccefff,
			9px -6px #a5d9ff,
			12px -8px #81bbff99,
			15px -10px #81bbff55;
		animation: shoot 0.85s 0.35s linear both;
	}
	@keyframes shoot {
		0% {
			opacity: 0;
		}
		18%,
		72% {
			opacity: 1;
		}
		100% {
			opacity: 0;
			transform: translate(-132px, 88px);
		}
	}
	.lights i {
		position: absolute;
		left: calc(34% + var(--n) * 7%);
		bottom: calc(10% + mod(var(--n) * 11, 29) * 1%);
		width: 3px;
		height: 3px;
		background: #fff4a8;
		animation: drift 1.25s calc(0.08s * var(--n)) both;
	}
	@keyframes drift {
		0% {
			opacity: 0;
		}
		35% {
			opacity: 1;
		}
		100% {
			opacity: 0;
			transform: translate(18px, -55px);
		}
	}
}
</style>
