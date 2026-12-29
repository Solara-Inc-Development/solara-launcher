<script setup lang="ts">
import { BoxesIcon, DownloadIcon, PlayIcon, SpinnerIcon, TrashIcon } from '@modrinth/assets'
import { Button, IconButton } from '@/solara-ui'
import { onMounted, ref } from 'vue'

import {
	createSolaraRustInstance,
	deleteSolaraRustInstance,
	ensureSolaraRustLoaded,
	playOrInstallSolaraRustInstance,
	refreshSolaraRust,
	solaraRustActiveId,
	solaraRustBusy,
	solaraRustCreating,
	solaraRustError,
	solaraRustInstances,
	solaraRustProgressPct,
	solaraRustProgressText,
	solaraRustRowLabel,
	solaraRustStatus,
} from './use-solara-rust'

const newInstanceName = ref('')

async function submitCreate() {
	const created = await createSolaraRustInstance(newInstanceName.value)
	if (created) newInstanceName.value = ''
}

onMounted(() => {
	ensureSolaraRustLoaded()
	if (
		solaraRustStatus.value === 'unknown' ||
		solaraRustStatus.value === 'download' ||
		solaraRustStatus.value === 'ready'
	) {
		solaraRustError.value = ''
		void refreshSolaraRust()
	}
})
</script>

<template>
	<section
		class="mt-3.5 rounded-2xl border border-solid border-surface-5 bg-surface-2 p-5"
		aria-label="Solara-Rust"
	>
		<div class="flex items-center gap-3.5">
			<div
				class="flex size-11 shrink-0 items-center justify-center rounded-xl border border-solid border-surface-5 bg-surface-3 text-brand"
			>
				<BoxesIcon class="size-5" aria-hidden="true" />
			</div>
			<div class="flex flex-col gap-1">
				<strong class="text-base text-contrast">Solara-Rust</strong>
				<p class="m-0 text-xs text-secondary">
					Create an instance first — files download inside your instance when you create or play it.
				</p>
			</div>
		</div>

		<form class="mt-4 flex flex-wrap items-center gap-2.5" @submit.prevent="submitCreate">
			<input
				v-model="newInstanceName"
				type="text"
				maxlength="48"
				placeholder="New Solara-Rust instance name"
				aria-label="New Solara-Rust instance name"
				class="min-w-48 flex-1 rounded-xl border border-solid border-surface-5 bg-surface-1 px-3 py-2 text-sm text-contrast placeholder:text-secondary focus:border-brand focus:outline-none"
				:disabled="solaraRustCreating"
			/>
			<Button
				type="colored"
				color="brand"
				native-type="submit"
				:disabled="solaraRustCreating || !newInstanceName.trim()"
			>
				Create Instance
			</Button>
		</form>

		<ul v-if="solaraRustInstances.length" class="m-0 mt-3 flex list-none flex-col gap-2 p-0">
			<li
				v-for="inst in solaraRustInstances"
				:key="inst.id"
				class="flex flex-col gap-2.5 rounded-xl border border-solid border-surface-5 bg-surface-1 px-3.5 py-2.5"
			>
				<div class="flex items-center justify-between gap-3">
					<div class="flex items-center gap-2">
						<strong class="text-sm text-contrast">{{ inst.name }}</strong>
						<span class="text-xs text-secondary">{{ inst.game_version }}</span>
					</div>
					<div class="flex items-center gap-2">
						<Button
							type="colored"
							color="brand"
							size="sm"
							:disabled="
								solaraRustBusy ||
								solaraRustStatus === 'unknown' ||
								solaraRustStatus === 'checking'
							"
							@click="playOrInstallSolaraRustInstance(inst.id)"
						>
							<SpinnerIcon
								v-if="solaraRustActiveId === inst.id && solaraRustBusy"
								class="size-3.5 animate-spin"
								aria-hidden="true"
							/>
							<DownloadIcon
								v-else-if="solaraRustStatus === 'download'"
								class="size-3.5"
								aria-hidden="true"
							/>
							<PlayIcon v-else class="size-3.5" aria-hidden="true" />
							{{ solaraRustRowLabel(inst.id) }}
						</Button>
						<IconButton
							type="quiet"
							size="sm"
							:circular="false"
							:disabled="solaraRustActiveId === inst.id && solaraRustBusy"
							label="Delete instance"
							@click="deleteSolaraRustInstance(inst.id)"
						>
							<TrashIcon class="size-3.5" aria-hidden="true" />
						</IconButton>
					</div>
				</div>

				<div
					v-if="solaraRustActiveId === inst.id && solaraRustProgressText"
					class="flex flex-col gap-1"
					role="status"
				>
					<div class="flex items-center justify-between gap-2 text-xs text-contrast">
						<span class="truncate">{{ solaraRustProgressText }}</span>
						<span v-if="solaraRustProgressPct !== null" class="shrink-0 font-semibold text-brand">
							{{ solaraRustProgressPct }}%
						</span>
					</div>
					<div class="h-2 overflow-hidden rounded-full bg-surface-4">
						<div
							class="h-full rounded-full bg-brand transition-[width] duration-200"
							:style="{ width: `${solaraRustProgressPct ?? 100}%` }"
						/>
					</div>
				</div>
			</li>
		</ul>

		<p v-if="solaraRustError" class="mb-0 mt-3 text-sm text-red" role="alert">
			{{ solaraRustError }}
		</p>
	</section>
</template>
