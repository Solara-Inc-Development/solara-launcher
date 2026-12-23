<script setup lang="ts">
defineProps<{ name: 'home' | 'library' | 'modpacks' | 'skins' | 'gallery' }>()
</script>

<template>
	<svg aria-hidden="true" shape-rendering="crispEdges" viewBox="0 0 20 20" fill="none">
		<g v-if="name === 'home'">
			<path fill="#8d4939" d="M13 2h3v6h-3zM3 8h14v9H3z" />
			<path fill="#ffce87" d="M5 8h10v8H5zM8 5h4v3H8z" />
			<path
				fill="#ce594a"
				d="M1 9h2V7h2V5h2V3h2V2h2v1h2v2h2v2h2v2h2v2h-4V9h-2V7h-2V6H9v1H7v2H5v2H1z"
			/>
			<path fill="#ff9569" d="M1 8h2V6h2V4h2V2h2V1h2v2H9v1H7v2H5v2H3v1H1z" />
			<path fill="#703d39" d="M8 11h4v6H8z" />
			<path class="window" fill="#ffdd64" d="M9 12h2v2H9z" />
			<path fill="#6dc386" d="M1 15h2v1h4v2H1zM13 16h3v-2h2v2h1v2h-6z" />
		</g>
		<g v-else-if="name === 'library'">
			<path fill="#a85447" d="M2 4h4v13H2z" />
			<path fill="#ff8d65" d="M2 4h3v12H2z" />
			<path fill="#008583" d="M7 2h4v15H7z" />
			<path fill="#65e0ba" d="M7 2h3v14H7z" />
			<path fill="#8384f5" d="M11 6h4v2h1v3h1v3h1v3h-4v-3h-1v-3h-1V8h-1z" />
			<path
				fill="#ffeaaf"
				d="M2 6h3v1H2zM2 13h3v1H2zM7 5h3v2H7zM7 13h3v1H7zM12 9h3v1h-3zM14 14h3v1h-3z"
			/>
			<path fill="#b98765" d="M1 17h18v1H1z" />
		</g>
		<g v-else-if="name === 'modpacks'">
			<path fill="#86512c" d="M1 7h18v10H1z" />
			<path fill="#f4a343" d="M2 11h16v4H2z" />
			<path fill="#ffdc83" d="M2 11h16v1H2z" />
			<path fill="#6a432a" d="M4 10h2v7H4zM14 10h2v7h-2zM1 9h18v2H1z" />
			<g class="lid">
				<path fill="#f4a343" d="M1 5h18v4H1z" />
				<path fill="#ffdc83" d="M1 4h18v2H1z" />
				<path fill="#6a432a" d="M4 4h2v5H4zM14 4h2v5h-2z" />
				<path fill="#d1e4fd" d="M8 8h4v5H8z" />
				<path fill="#57668f" d="M9 10h2v2H9z" />
			</g>
		</g>
		<g v-else-if="name === 'skins'">
			<path fill="#a358be" d="M4 3h3v3h6V3h3v2h3v6h-3v6H4v-6H1V5h3z" />
			<path fill="#f79bd6" d="M4 3h3v4h6V3h3v2h2v4h-4v6H5V9H1V5h3z" />
			<path class="stitch" fill="#ffe5c0" d="M9 9h2v1h1v2h-1v1H9v-1H8v-2h1zM2 5h4v1H2z" />
		</g>
		<g v-else>
			<path fill="#f6ebd7" d="M1 3h18v14H1z" />
			<path fill="#85b9ff" d="M2 4h16v11H2z" />
			<path class="sun" fill="#ffefb5" d="M12 5h3v3h-3z" />
			<path fill="#337681" d="M2 11h2V9h2V7h2v2h2v2h2v4H2z" />
			<path fill="#71c379" d="M7 15v-2h3v-2h2v-1h3v2h3v3z" />
		</g>
	</svg>
</template>

<style scoped lang="scss">
@media (prefers-reduced-motion: no-preference) {
	.lid,
	.sun,
	.window,
	.stitch {
		transition:
			transform 180ms steps(3),
			fill 160ms ease;
	}
	:is(.nav-button:hover, .nav-button:focus-visible) .lid {
		transform: translateY(-3px);
	}
	:is(.nav-button:hover, .nav-button:focus-visible) .sun {
		transform: translate(-3px, -1px);
	}
	:is(.nav-button:hover, .nav-button:focus-visible) .window,
	:is(.nav-button:hover, .nav-button:focus-visible) .stitch {
		fill: white;
	}
}
</style>
