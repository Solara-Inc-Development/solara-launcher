<script setup lang="ts">
import { StarIcon } from '@modrinth/assets'
import type { GameInstance } from '@/helpers/types'
import { isFavorite, useFavorites } from './use-favorites'

defineProps<{ instance: GameInstance }>()
const { pending, toggleFavorite } = useFavorites()
</script>

<template>
	<button
		type="button"
		class="favorite-button"
		:aria-pressed="isFavorite(instance)"
		:aria-label="`Favorite ${instance.name}`"
		:title="isFavorite(instance) ? 'Remove from favorites' : 'Add to favorites'"
		:disabled="pending.has(instance.id)"
		@click.stop="toggleFavorite(instance)"
	>
		<StarIcon class="size-4" />
	</button>
</template>

<style scoped>
.favorite-button {
	display: grid;
	place-items: center;
	width: 2rem;
	height: 2rem;
	color: inherit;
	border: none;
	background: transparent;
	cursor: pointer;
	border-radius: 0.55rem;
}
.favorite-button:hover {
	background: color-mix(in srgb, currentColor 10%, transparent);
}
.favorite-button[aria-pressed='true'] {
	color: #ffbf54;
}
.light-mode .favorite-button[aria-pressed='true'] {
	color: #ad6300;
}
.favorite-button[aria-pressed='true'] svg {
	fill: currentColor;
}
@media (prefers-reduced-motion: no-preference) {
	.favorite-button:active svg {
		transform: scale(0.78);
	}
	.favorite-button svg {
		transition: transform 0.18s ease;
	}
	.favorite-button[aria-pressed='true'] svg {
		animation: star 0.32s ease-out;
	}
	@keyframes star {
		50% {
			transform: scale(1.3) rotate(16deg);
		}
	}
}
</style>
