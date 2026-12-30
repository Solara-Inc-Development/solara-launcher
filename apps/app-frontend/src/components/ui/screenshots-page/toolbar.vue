<script setup lang="ts">
import { ArrowUpDownIcon, LayoutGridIcon, SearchIcon, SquarePlusIcon } from '@modrinth/assets'
import {
	Combobox,
	type ComboboxOption,
	defineMessages,
	useVIntl,
} from '@modrinth/ui'
import { Button, Input } from '@/solara-ui'

const search = defineModel<string>('search', { required: true })
const sort = defineModel<string>('sort', { required: true })
const group = defineModel<string>('group', { required: true })

defineProps<{
	sortOptions: ComboboxOption<string>[]
	groupOptions: ComboboxOption<string>[]
}>()

const emit = defineEmits<{
	(e: 'new-group'): void
}>()

const { formatMessage } = useVIntl()
const messages = defineMessages({
	search: { id: 'app.screenshots.search', defaultMessage: 'Search' },
	newGroup: { id: 'app.screenshots.group.new', defaultMessage: 'New group' },
	sortBy: { id: 'app.screenshots.sort-by', defaultMessage: 'Sort by' },
	groupBy: { id: 'app.screenshots.group-by', defaultMessage: 'Group by' },
})
</script>

<template>
	<div class="rounded-2xl bg-bg-raised p-3.5 flex flex-col gap-2.5">
		<div class="flex flex-wrap gap-2">
			<Input
				v-model="search"
				:icon="SearchIcon"
				type="text"
				:placeholder="formatMessage(messages.search)"
				clearable
				wrapper-class="min-w-[16rem] flex-1"
			/>
			<Button color="brand" @click="emit('new-group')">
				<SquarePlusIcon />
				{{ formatMessage(messages.newGroup) }}
			</Button>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			<Combobox
				v-model="sort"
				class="w-max"
				:options="sortOptions"
				:show-icon-in-selected="false"
				dropdown-min-width="160px"
			>
				<template #prefix>
					<ArrowUpDownIcon
						class="size-4 text-brand"
						:aria-label="formatMessage(messages.sortBy)"
					/>
				</template>
				<template #selected="{ label }">
					<span>{{ label }}</span>
				</template>
			</Combobox>
			<Combobox
				v-model="group"
				class="w-max"
				:options="groupOptions"
				:show-icon-in-selected="false"
				dropdown-min-width="160px"
			>
				<template #prefix>
					<LayoutGridIcon
						class="size-4 text-brand"
						:aria-label="formatMessage(messages.groupBy)"
					/>
				</template>
				<template #selected="{ label }">
					<span>{{ label }}</span>
				</template>
			</Combobox>
		</div>
	</div>
</template>
