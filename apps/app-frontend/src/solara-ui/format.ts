const BYTE_UNITS = ['B', 'KiB', 'MiB', 'GiB', 'TiB'] as const

/**
 * Independent binary byte-size formatter for Solara Launcher downloads & diagnostics.
 */
export function formatSolaraBytes(value: number | null | undefined, fractionDigits = 1): string {
	const safe = typeof value === 'number' && Number.isFinite(value) && value > 0 ? value : 0
	if (safe < 1024) return `${Math.round(safe)} B`
	let size = safe
	let unitIndex = 0
	while (size >= 1024 && unitIndex < BYTE_UNITS.length - 1) {
		size /= 1024
		unitIndex += 1
	}
	return `${size.toFixed(fractionDigits)} ${BYTE_UNITS[unitIndex]}`
}

export function useFormatBytes(): (value: number | null | undefined) => string {
	return (value) => formatSolaraBytes(value)
}
