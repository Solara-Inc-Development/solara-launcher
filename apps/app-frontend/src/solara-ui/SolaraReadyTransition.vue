<script setup lang="ts">
import type { Ref } from 'vue'
import { computed, onBeforeUnmount, ref, toRef, watch } from 'vue'

import { injectLoadingState, type LoadingStateProvider } from './loading-state'

const props = withDefaults(
	defineProps<{
		pending: boolean | Ref<boolean>
		duration?: number
		silent?: boolean
	}>(),
	{
		duration: 200,
		silent: false,
	},
)

const pendingRef = toRef(props, 'pending') as Ref<boolean | Ref<boolean>>
const isPending = computed(() => {
	const value = pendingRef.value
	return typeof value === 'boolean' ? value : Boolean(value.value)
})

const hasBeenPending = ref(false)
const useShell = computed(() => isPending.value || hasBeenPending.value)

const loadingState = injectLoadingState(null as unknown as LoadingStateProvider)
let token: symbol | null = null

function release() {
	if (token && loadingState) {
		loadingState.end(token)
	}
	token = null
}

watch(
	isPending,
	(now) => {
		if (now) hasBeenPending.value = true
		if (loadingState && !props.silent && typeof window !== 'undefined') {
			if (now) {
				if (!token) token = loadingState.begin()
			} else {
				release()
			}
		}
	},
	{ immediate: true },
)

onBeforeUnmount(release)
</script>

<template>
	<template v-if="useShell">
		<Transition name="sol-ready-fade" mode="out-in" :duration="props.duration">
			<div v-if="!isPending" key="content" class="sol-ready-content">
				<slot />
			</div>
			<div v-else key="pending" aria-hidden="true" class="sol-ready-pending" />
		</Transition>
	</template>
	<slot v-else />
</template>

<style scoped>
.sol-ready-fade-enter-active,
.sol-ready-fade-leave-active {
	transition: opacity v-bind('`${props.duration}ms`') ease-in-out;
}

.sol-ready-fade-enter-from,
.sol-ready-fade-leave-to {
	opacity: 0;
}

.sol-ready-content {
	width: 100%;
}

.sol-ready-pending {
	width: 100%;
	height: 100%;
}
</style>
