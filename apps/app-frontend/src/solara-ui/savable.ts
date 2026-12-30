import { type ComputedRef, computed, type Ref, ref, watch } from 'vue'

function cloneValue<T>(value: T): T {
	if (value === null || typeof value !== 'object') return value
	if (value instanceof Date) return new Date(value.getTime()) as T
	if (value instanceof RegExp) return new RegExp(value.source, value.flags) as T
	if (Array.isArray(value)) return value.map((item) => cloneValue(item)) as T
	if (value instanceof Set) {
		return new Set(Array.from(value, (item) => cloneValue(item))) as T
	}
	if (value instanceof Map) {
		return new Map(Array.from(value, ([k, v]) => [cloneValue(k), cloneValue(v)])) as T
	}
	const out: Record<string, unknown> = {}
	for (const key of Object.keys(value)) {
		out[key] = cloneValue((value as Record<string, unknown>)[key])
	}
	return out as T
}

function valuesEqual(a: unknown, b: unknown): boolean {
	if (Object.is(a, b)) return true
	if (a === null || b === null || typeof a !== 'object' || typeof b !== 'object') return false
	if (a instanceof Date && b instanceof Date) return a.getTime() === b.getTime()
	if (a instanceof RegExp && b instanceof RegExp) return a.source === b.source && a.flags === b.flags
	if (Array.isArray(a) || Array.isArray(b)) {
		if (!Array.isArray(a) || !Array.isArray(b) || a.length !== b.length) return false
		return a.every((item, idx) => valuesEqual(item, b[idx]))
	}
	if (a instanceof Set && b instanceof Set) {
		if (a.size !== b.size) return false
		for (const item of a) if (!b.has(item)) return false
		return true
	}
	if (a instanceof Map && b instanceof Map) {
		if (a.size !== b.size) return false
		for (const [k, v] of a) if (!b.has(k) || !valuesEqual(v, b.get(k))) return false
		return true
	}
	const keysA = Object.keys(a as Record<string, unknown>)
	const keysB = Object.keys(b as Record<string, unknown>)
	if (keysA.length !== keysB.length) return false
	return keysA.every(
		(key) =>
			Object.prototype.hasOwnProperty.call(b, key) &&
			valuesEqual((a as Record<string, unknown>)[key], (b as Record<string, unknown>)[key]),
	)
}

/**
 * Independent dirty-tracking form helper for Solara Launcher settings panels.
 */
export function useSavable<T extends Record<string, unknown>>(
	data: () => T,
	save: (changes: Partial<T>) => void | Promise<void>,
): {
	saved: ComputedRef<T>
	current: Ref<T>
	changes: ComputedRef<Partial<T>>
	hasChanges: ComputedRef<boolean>
	saving: Ref<boolean>
	reset: () => void
	save: () => Promise<void>
} {
	const saved = computed(data)
	const current = ref(cloneValue(data())) as Ref<T>
	const saving = ref(false)

	const changes = computed<Partial<T>>(() => {
		const diff: Partial<T> = {}
		for (const key of Object.keys(current.value) as (keyof T)[]) {
			if (!valuesEqual(saved.value[key], current.value[key])) {
				diff[key] = current.value[key]
			}
		}
		return diff
	})

	const hasChanges = computed(() => Object.keys(changes.value).length > 0)

	watch(
		saved,
		(next, prev) => {
			if (valuesEqual(current.value, prev)) {
				current.value = cloneValue(next)
			}
		},
		{ deep: true },
	)

	const reset = () => {
		current.value = cloneValue(data())
	}

	const commit = async () => {
		if (!hasChanges.value) return
		saving.value = true
		try {
			await save(changes.value)
			current.value = cloneValue(data())
		} finally {
			saving.value = false
		}
	}

	return { saved, current, changes, hasChanges, saving, reset, save: commit }
}
