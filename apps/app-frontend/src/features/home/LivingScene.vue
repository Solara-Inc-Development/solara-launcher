<script setup lang="ts">
import { effect } from './motion'
import type { Scene } from './scenes'

defineProps<{ scene: Scene }>()
</script>

<template>
	<!-- The overlay uses the same 576 × 178 coordinates and crop as the painted sky. -->
	<div class="weather" :class="scene" aria-hidden="true">
		<div v-if="scene !== 'lookout'" class="horizon">
			<i class="cloud" />
			<i class="smoke" />
			<i class="smoke later" />
			<i class="water" />
			<i v-if="scene === 'night'" class="stars" />
			<svg
				v-else-if="effect === 'Natural'"
				class="birds"
				viewBox="0 0 40 16"
				fill="currentColor"
				shape-rendering="crispEdges"
			>
				<path
					d="M0 5h2v1h2v1h2V6h2V5h2v1H8v1H6v2H4V7H2V6H0zM16 0h2v1h2v1h2V1h2V0h2v1h-2v1h-2v2h-2V2h-2V1h-2zM26 9h2v1h2v1h2v-1h2V9h2v1h-2v1h-2v2h-2v-2h-2v-1h-2z"
				/>
			</svg>
		</div>
		<div v-else class="horizon"><i class="stars" /><i class="water" /><i class="beacon" /></div>
		<i v-if="effect === 'Natural'" class="motes" />
		<div
			v-else-if="effect === 'Rain' || effect === 'Snow'"
			class="precipitation"
			:class="effect.toLowerCase()"
		>
			<i class="near" />
			<i class="far" />
		</div>
	</div>
</template>

<style scoped lang="scss">
.weather {
	position: absolute;
	inset: 0;
	pointer-events: none;
	overflow: hidden;
	container-type: size;
	--glint: #fff8bf;
	--mist: #fffedf;
}
.beacon {
	left: 78.5%;
	top: 27%;
	width: 0.55%;
	aspect-ratio: 1;
	background: #ff6353;
	box-shadow: 0 0 0.4rem #ff604b;
	animation: signal 3s steps(1) infinite;
}
@keyframes signal { 10%, 40% { opacity: 0; } 30% { opacity: 1; } }
.night {
	--glint: #b4e1ff;
	--mist: #9eb8ff;
}
.dusk {
	--glint: #ffdc93;
	--mist: #ffe6b6;
}
.horizon {
	position: absolute;
	top: 50%;
	left: 73%;
	width: max(100cqw, 323.596cqh);
	aspect-ratio: 576 / 178;
	translate: -73% -50%;
	container-type: inline-size;
}
i,
svg {
	position: absolute;
	display: block;
}
.cloud {
	top: 11%;
	left: 32%;
	width: 10%;
	height: 5%;
	background: var(--mist);
	clip-path: polygon(
		0 80%,
		18% 80%,
		18% 60%,
		26% 60%,
		26% 30%,
		38% 30%,
		38% 0,
		57% 0,
		57% 30%,
		65% 30%,
		65% 60%,
		83% 60%,
		83% 80%,
		100% 80%,
		100% 100%,
		0 100%
	);
	animation: sail 31s -9s linear infinite;
}
.smoke {
	left: 83%;
	top: 32%;
	width: 0.72%;
	aspect-ratio: 1;
	background: var(--mist);
	box-shadow: 0.32cqw -0.35cqw var(--mist);
	animation: puff 5.6s steps(35) infinite;
	&.later {
		animation-delay: -2.8s;
	}
}
.water {
	left: 62%;
	top: 72%;
	height: 0.17cqw;
	width: 1.9%;
	color: var(--glint);
	background: currentColor;
	box-shadow:
		2.8cqw 1cqw,
		-1.3cqw 2cqw,
		1cqw 3cqw,
		4cqw 4.5cqw,
		-0.8cqw 5.5cqw;
	animation: ripple 3.6s steps(16) alternate infinite;
}
.stars,
.motes {
	width: 2px;
	height: 2px;
	background: currentColor;
}
.stars {
	left: 52%;
	top: 13%;
	color: #e7efff;
	box-shadow:
		1px 0,
		-1px 0,
		0 1px,
		0 -1px,
		29cqw 2cqw,
		3cqw 3cqw,
		-7cqw -2cqw,
		9cqw -1cqw,
		17cqw 2cqw,
		36cqw -1cqw;
	animation: glimmer 4.3s ease-in-out alternate infinite;
}
.birds {
	top: 27%;
	left: 59%;
	width: 5%;
	color: #21243d;
	animation: flock 19s -4s linear infinite;
}
.motes {
	bottom: 12%;
	left: 73%;
	color: #ffe28a;
	box-shadow:
		2cqw -1cqw,
		8cqw -3cqw,
		16cqw 1cqw,
		11cqw 2cqw,
		-13cqw -1cqw,
		-28cqw 1cqw;
	animation: fireflies 6.7s -2s ease-in-out infinite;
}
@keyframes sail {
	0% {
		transform: translateX(-80%);
		opacity: 0;
	}
	20%,
	75% {
		opacity: 0.52;
	}
	100% {
		transform: translateX(230%);
		opacity: 0;
	}
}
@keyframes puff {
	0% {
		opacity: 0;
	}
	18% {
		opacity: 0.57;
	}
	55% {
		transform: translate(1.3cqw, -2.5cqw) scale(1.5);
	}
	100% {
		opacity: 0;
		transform: translate(3.9cqw, -5.1cqw) scale(2);
	}
}
@keyframes ripple {
	from {
		opacity: 0.24;
		transform: translateX(-20%) scaleX(0.65);
	}
	to {
		opacity: 0.86;
		transform: translateX(25%) scaleX(1.18);
	}
}
@keyframes glimmer {
	from {
		opacity: 0.15;
	}
	to {
		opacity: 1;
	}
}
@keyframes flock {
	0% {
		transform: translate(-18cqw, 2cqw);
		opacity: 0;
	}
	15%,
	65% {
		opacity: 0.7;
	}
	90%,
	100% {
		transform: translate(20cqw, -7cqw);
		opacity: 0;
	}
}
@keyframes fireflies {
	0%,
	100% {
		opacity: 0;
	}
	36% {
		opacity: 1;
		transform: translate(5px, -16px);
	}
	72% {
		opacity: 0.42;
		transform: translate(-7px, -30px);
	}
	100% {
		transform: translate(10px, -52px);
	}
}
.precipitation {
	position: absolute;
	inset: 0;
	mask-image: linear-gradient(90deg, transparent 8%, black 55%);
	overflow: hidden;
	i {
		inset: -160px -40px 0;
		animation: settle 7.5s linear infinite;
		background: url('./snow.svg?url') repeat;
		opacity: 0.85;
	}
	.far {
		background-size: 144px 120px;
		background-position: 28px 64px;
		opacity: 0.52;
		animation-duration: 10s;
		animation-name: settle-far;
	}
	&.rain {
		background-color: #102e4d36;
		i {
			inset-inline: -15%;
			transform: skewX(-11deg);
			background-image: url('./rain.svg?url');
			animation: shower 0.62s linear infinite;
			opacity: 0.56;
		}
		.far {
			animation: shower-far 0.85s linear infinite;
			opacity: 0.3;
		}
	}
}
@keyframes settle {
	25% {
		transform: translate(8px, 40px);
	}
	75% {
		transform: translate(-8px, 120px);
	}
	100% {
		transform: translateY(160px);
	}
}
@keyframes settle-far {
	50% {
		transform: translate(9px, 60px);
	}
	100% {
		transform: translateY(120px);
	}
}
@keyframes shower {
	to {
		transform: skewX(-11deg) translateY(160px);
	}
}
@keyframes shower-far {
	to {
		transform: skewX(-11deg) translateY(120px);
	}
}
</style>
