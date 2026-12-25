<template>
	<div
		:class="[
			'relative grid grid-cols-[1.5rem_minmax(0,1fr)_auto] gap-x-2.5 rounded-2xl border border-solid p-4 text-contrast',
			centerContent ? 'items-center' : 'items-start',
			progress != null ? 'overflow-hidden pb-5' : '',
			toneClass,
		]"
	>
		<slot name="icon" :icon-class="['h-6 w-6 flex-none', iconToneClass]">
			<svg
				v-if="type === 'success'"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				stroke-linecap="round"
				stroke-linejoin="round"
				:class="['h-6 w-6 flex-none', iconToneClass]"
				aria-hidden="true"
			>
				<circle cx="12" cy="12" r="10" />
				<path d="m9 12 2 2 4-4" />
			</svg>
			<svg
				v-else-if="type === 'critical'"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				stroke-linecap="round"
				stroke-linejoin="round"
				:class="['h-6 w-6 flex-none', iconToneClass]"
				aria-hidden="true"
			>
				<circle cx="12" cy="12" r="10" />
				<path d="M12 8v4m0 4h.01" />
			</svg>
			<svg
				v-else-if="type === 'warning' || type === 'circle-warning' || type === 'moderation'"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				stroke-linecap="round"
				stroke-linejoin="round"
				:class="['h-6 w-6 flex-none', iconToneClass]"
				aria-hidden="true"
			>
				<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z" />
				<path d="M12 9v4m0 4h.01" />
			</svg>
			<svg
				v-else
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="2"
				stroke-linecap="round"
				stroke-linejoin="round"
				:class="['h-6 w-6 flex-none', iconToneClass]"
				aria-hidden="true"
			>
				<circle cx="12" cy="12" r="10" />
				<path d="M12 16v-4m0-4h.01" />
			</svg>
		</slot>

		<div
			class="col-start-2 min-w-0"
			:class="
				inlineActions && !showActionsUnderneath && $slots.actions
					? ['flex flex-wrap gap-x-4 gap-y-3', centerContent ? 'items-center' : 'items-start']
					: 'flex flex-1 flex-col gap-1.5'
			"
		>
			<div class="flex min-w-0 flex-1 flex-col gap-1.5">
				<div
					v-if="header || $slots.header"
					class="flex flex-wrap items-center gap-2 text-lg font-semibold leading-6"
				>
					<slot name="header">{{ header }}</slot>
				</div>
				<div v-if="!!$slots.default || body" class="font-normal leading-tight text-contrast/85">
					<slot>{{ body }}</slot>
				</div>
			</div>
			<div
				v-if="inlineActions && !showActionsUnderneath && $slots.actions"
				class="ml-auto flex shrink-0 items-center justify-end self-center"
			>
				<slot name="actions" />
			</div>
			<div v-else-if="showActionsUnderneath || $slots.actions" class="mt-2">
				<slot name="actions" />
			</div>
		</div>

		<div
			v-if="$slots['top-right-actions'] || dismissible"
			class="col-start-3 row-start-1 flex shrink-0 items-center gap-2 self-start"
		>
			<slot name="top-right-actions" />
			<button
				v-if="dismissible"
				type="button"
				aria-label="Dismiss"
				class="inline-flex size-8 cursor-pointer items-center justify-center rounded-lg border-none bg-transparent text-inherit transition-opacity hover:opacity-80"
				@click="$emit('dismiss')"
			>
				<svg
					viewBox="0 0 24 24"
					class="size-4"
					fill="none"
					stroke="currentColor"
					stroke-width="2"
					stroke-linecap="round"
					aria-hidden="true"
				>
					<path d="M18 6 6 18M6 6l12 12" />
				</svg>
			</button>
		</div>

		<div
			v-if="progress != null"
			class="absolute inset-x-0 bottom-0 h-1 overflow-hidden bg-surface-4"
			role="progressbar"
			:aria-valuenow="waiting ? undefined : Math.round(normalizedProgress * 100)"
			aria-valuemin="0"
			aria-valuemax="100"
		>
			<div
				class="h-full rounded-r-full bg-brand transition-[width] duration-200 ease-in-out"
				:style="waiting ? { width: '25%' } : { width: `${normalizedProgress * 100}%` }"
			/>
		</div>
	</div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

type AdmonitionType =
	| 'info'
	| 'warning'
	| 'critical'
	| 'success'
	| 'moderation'
	| 'circle-warning'
	| 'neutral'

const props = withDefaults(
	defineProps<{
		type?: AdmonitionType
		header?: string
		body?: string
		inlineActions?: boolean
		showActionsUnderneath?: boolean
		dismissible?: boolean
		progress?: number
		progressColor?: 'info' | 'warning' | 'critical' | 'success' | 'blue' | 'green' | 'red'
		waiting?: boolean
		timestamp?: Date | string | number
		centerContent?: boolean
	}>(),
	{
		type: 'info',
		header: '',
		body: '',
		inlineActions: false,
		showActionsUnderneath: false,
		dismissible: false,
		progress: undefined,
		progressColor: undefined,
		waiting: false,
		timestamp: undefined,
		centerContent: false,
	},
)

defineEmits<{
	dismiss: []
}>()

const normalizedProgress = computed(() => Math.min(Math.max(props.progress ?? 0, 0), 1))

const TONE_MAP: Record<AdmonitionType, string> = {
	info: 'border-brand-blue bg-bg-blue',
	warning: 'border-brand-orange bg-bg-orange',
	'circle-warning': 'border-brand-orange bg-bg-orange',
	critical: 'border-brand-red bg-bg-red',
	success: 'border-brand-green bg-bg-green',
	moderation: 'border-brand-orange bg-bg-orange',
	neutral: 'border-surface-4 bg-surface-3',
}

const ICON_TONE_MAP: Record<AdmonitionType, string> = {
	info: 'text-brand-blue',
	warning: 'text-brand-orange',
	'circle-warning': 'text-brand-orange',
	critical: 'text-brand-red',
	success: 'text-brand-green',
	moderation: 'text-brand-orange',
	neutral: 'text-secondary',
}

const toneClass = computed(() => TONE_MAP[props.type] ?? TONE_MAP.info)
const iconToneClass = computed(() => ICON_TONE_MAP[props.type] ?? ICON_TONE_MAP.info)
</script>
