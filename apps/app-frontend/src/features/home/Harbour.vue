<script setup lang="ts">
import { effect } from './motion'
</script>

<template>
	<!-- Fixed to the frame, so scrolling a long list never repaints the skyline. -->
	<div v-if="effect !== 'Off'" v-landscape-motion class="harbour" aria-hidden="true">
		<svg viewBox="0 0 320 74" shape-rendering="crispEdges" focusable="false">
			<path
				fill="currentColor"
				opacity=".3"
				d="M0 74v-3h28v-3h19v-2h13v-3h8v-3h12v-4h4v-3h4v-3h4v-3h6v-3h8v4h5v3h6v4h8v3h18v-5h6v-5h8v-5h7v-4h4v-3h7v-4h10v4h7v5h7v5h9v5h15v-5h10v-4h9v-6h8v-5h5v-5h6v-4h5v-4h11v6h6v4h4v3h9v3h8v-3h16v43z"
			/>
			<path
				fill="currentColor"
				opacity=".48"
				d="M46 74v-3h34v-2h12v-2h8v-2h13v-3h20v-3h9v-5h14v-4h14v4h13v4h35v-4h18v-4h32v-3h25v-2h27v28z"
			/>
			<path
				fill="currentColor"
				d="M92 74v-1h25v-3h19v-2h19v-3h20v-2h12V50h-3v-3h3v-3h4v-4h4v-3h6v3h4v4h4v3h3v3h-3v10h10V39h-3v-3h3v-4h3v-4h3v-5h3v-9h2v9h3v5h3v4h3v4h3v3h-3v18h7V45h-3v-3h3v-3h4v-3h5v-3h10v-6h4v6h6v3h4v3h4v3h3v3h-3v10h6v-5h12v-5h19v29z"
			/>
			<path
				fill="var(--lamps)"
				d="M191 53h2v4h-2zM201 53h3v4h-3zM224 42h3v5h-3zM231 42h3v5h-3zM251 48h3v3h-3zM257 48h3v3h-3zM269 48h3v3h-3zM275 48h3v3h-3z"
			/>
			<path class="chimney" fill="currentColor" d="M265 24h3v2h-3zM268 21h5v2h-5zM273 18h6v2h-6z" />
			<path
				class="fireflies"
				fill="var(--lamps)"
				d="M68 44h1v1h-1zM115 38h1v1h-1zM167 23h2v1h-2zM194 12h1v1h-1zM256 8h1v1h-1zM300 26h1v1h-1z"
			/>
			<g class="airship" fill="currentColor">
				<path
					d="M89 16h4v-3h5v-2h16v2h5v3h3v-2h5v5h-3v2h3v5h-5v-2h-4v2h-5v3h-2v2h-11v-2h-2v-3h-5v-2h-4v-2h-2v-4h2z"
				/>
				<path
					fill="var(--lamps)"
					d="M96 15h4v-2h12v2h-11v1h-5zM101 27h2v2h-2zM105 27h2v2h-2zM109 27h2v2h-2z"
				/>
			</g>
		</svg>
	</div>
</template>

<style lang="scss" scoped>
.harbour {
	position: absolute;
	right: 0;
	bottom: 0;
	z-index: -1;
	pointer-events: none;
	width: min(56%, 39rem);
	color: color-mix(in srgb, #68adcc 23%, var(--color-bg));
	--lamps: color-mix(in srgb, #ffbd64 55%, var(--color-bg));
	svg {
		height: auto;
		display: block;
		width: 100%;
	}
}
@media (prefers-reduced-motion: no-preference) {
	html[data-window-active]:not([data-reduce-motion])
		body:not(:has(.modal-container.shown, dialog[open]))
		.harbour[data-in-view] {
		.airship {
			animation: sail-home 21s ease-in-out alternate infinite;
		}
		.chimney {
			animation: stove 3.6s steps(9) infinite;
		}
		.fireflies {
			animation: flicker 4s ease-in-out alternate infinite;
		}
	}
}
@keyframes sail-home {
	from {
		transform: translate(15px, 0);
	}
	50% {
		transform: translate(-14px, 6px);
	}
	to {
		transform: translate(-42px, -4px);
	}
}
@keyframes stove {
	from {
		opacity: 0.9;
	}
	to {
		transform: translate(7px, -8px);
		opacity: 0;
	}
}
@keyframes flicker {
	from {
		opacity: 0.2;
	}
	to {
		transform: translate(4px, 6px);
	}
}
</style>
