<script setup lang="ts">
import { computed } from 'vue'

import { coverFor } from './scenes'

const props = defineProps<{ id: string }>()
const cover = computed(() => coverFor(props.id))
</script>

<template>
	<!-- The transparent layer shares the crop of the 320 × 144 pixel print. -->
	<span class="print" aria-hidden="true">
		<img :src="cover.src" alt="" />
		<svg viewBox="0 0 160 72" preserveAspectRatio="xMidYMid slice" shape-rendering="crispEdges">
			<path
				v-if="cover.label === 'Grove'"
				class="motes"
				fill="#fff5bf"
				d="M28 32h2v2h-2zM58 22h2v2h-2zM94 38h2v2h-2zM122 24h2v2h-2zM140 44h2v2h-2z"
			/>
			<path
				v-else-if="cover.label === 'Cherry lake' || cover.label === 'Lantern shrine'"
				class="petals"
				fill="#fff1e5"
				d="M24 16h3v2h-3zM65 25h2v2h-2zM41 32h3v1h-3zM110 8h3v2h-3zM99 38h2v1h-2zM115 46h3v2h-3zM35 44h3v2h-3z"
			/>
			<path
				v-else-if="cover.label === 'Twilight'"
				class="motes"
				fill="#ffe9a6"
				d="M42 18h1v1h-1zM74 14h2v1h-2zM108 26h1v1h-1zM132 19h2v1h-2zM124 38h1v1h-1z"
			/>
			<path
				v-else-if="cover.label === 'Frost' || cover.label === 'Aurora fjord'"
				class="flurry"
				fill="white"
				d="M9 1h2v2H9zM24 28h2v2h-2zM51 4h1v1h-1zM61 17h2v2h-2zM46 36h2v2h-2zM76 5h2v2h-2zM88 26h2v2h-2zM97 41h1v1h-1zM117 32h2v2h-2zM136 15h2v2h-2zM151 10h1v1h-1z"
			/>
			<path
				v-else-if="cover.label === 'Canyon' || cover.label === 'Sky citadel'"
				class="motes"
				fill="#ffe2a2"
				d="M28 24h2v2h-2zM64 34h2v2h-2zM98 18h2v2h-2zM118 42h2v2h-2zM140 28h2v2h-2z"
			/>
			<path
				v-else-if="cover.label === 'Coral lagoon'"
				class="ripples"
				fill="#fff7c2"
				d="M36 45h12v1H36zM66 53h9v1H66zM88 60h11v1H88z"
			/>
			<path
				v-else-if="cover.label === 'Mushroom isle' || cover.label === 'Lush cavern'"
				class="spores"
				fill="#9effec"
				d="M28 29h2v2h-2zM48 39h2v2h-2zM114 42h2v2h-2zM136 27h2v2h-2zM94 49h2v2h-2z"
			/>
			<path
				v-else-if="cover.label === 'Bamboo canopy'"
				class="fireflies"
				fill="#eefc9e"
				d="M42 28h2v2h-2zM64 38h2v2h-2zM86 24h2v2h-2zM118 44h2v2h-2zM136 32h2v2h-2z"
			/>
			<path
				v-else-if="cover.label === 'Endspire'"
				class="crystals"
				fill="#ffffff"
				d="M31 19h2v2h-2zM53 11h2v2h-2zM79 6h2v2h-2zM107 14h2v2h-2zM127 22h2v2h-2z"
			/>
			<path
				v-else-if="cover.label === 'Crimson bastion'"
				class="cinders"
				fill="#3df5e6"
				d="M63 42h2v2h-2zM93 42h2v2h-2zM42 54h2v2h-2zM118 52h2v2h-2zM78 58h2v2h-2z"
			/>
			<path
				v-else-if="cover.label === 'Sunlit meadow'"
				class="motes"
				fill="#fff8c9"
				d="M26 38h2v2h-2zM58 46h2v2h-2zM88 40h2v2h-2zM124 29h2v2h-2zM142 48h2v2h-2z"
			/>
			<path
				v-else
				class="cinders"
				fill="#ffeb8c"
				d="M53 42h2v2h-2zM76 38h1v3h-1zM93 26h2v3h-2zM99 34h1v2h-1zM116 38h2v2h-2zM111 49h1v3h-1z"
			/>
		</svg>
	</span>
</template>

<style scoped lang="scss">
.print {
	display: block;
	position: relative;
	height: 100%;
	width: 100%;
	pointer-events: none;
}
img,
svg {
	display: block;
	position: absolute;
	inset: 0;
	width: 100%;
	height: 100%;
	object-fit: cover;
	image-rendering: pixelated;
}
.sails {
	transform-origin: 90px 28px;
}
.beam,
.cinders,
.flurry,
.steam,
.petals,
.ripples,
.spores,
.fireflies,
.crystals,
.motes {
	opacity: 0;
}
@media (prefers-reduced-motion: no-preference) {
	.print {
		transition: transform 340ms ease;
	}
	html:not([data-reduce-motion]) button:is(:hover, :focus-visible) .print {
		transform: scale(1.055);
	}
	// These effects only exist on the one print currently being explored.
	html[data-window-active]:not([data-reduce-motion], [data-scenery-effect='Off'])
		body:not(:has(.modal-container.shown, dialog[open]))
		button:is(:hover, :focus-visible)
		.print {
		.sails {
			animation: spin-mill 5s steps(72) infinite;
		}
		.beam {
			animation: coast 2.8s ease-in-out infinite;
		}
		.petals {
			animation: petals 2.2s steps(28) infinite;
		}
		.flurry {
			animation: snow 1.7s steps(26) infinite;
		}
		.steam {
			animation: smoke 1.25s steps(14) infinite;
		}
		.cinders,
		.spores {
			animation: sparks 1.5s steps(20) infinite;
		}
		.ripples {
			animation: coast 2.2s ease-in-out infinite;
		}
		.fireflies,
		.motes {
			animation: petals 2.4s steps(24) infinite;
		}
		.crystals {
			animation: coast 1.6s steps(4) infinite;
		}
	}
}
@keyframes spin-mill {
	to {
		transform: rotate(360deg);
	}
}
@keyframes coast {
	45% {
		opacity: 0.64;
	}
}
@keyframes petals {
	15%,
	75% {
		opacity: 1;
	}
	55% {
		transform: translate(12px, 14px);
	}
	to {
		transform: translate(9px, 25px);
	}
}
@keyframes snow {
	20%,
	80% {
		opacity: 1;
	}
	to {
		transform: translate(-10px, 32px);
	}
}
@keyframes smoke {
	35% {
		opacity: 0.68;
	}
	to {
		transform: translate(-14px, -10px);
	}
}
@keyframes sparks {
	20%,
	60% {
		opacity: 1;
	}
	to {
		transform: translate(6px, -25px);
	}
}
</style>
