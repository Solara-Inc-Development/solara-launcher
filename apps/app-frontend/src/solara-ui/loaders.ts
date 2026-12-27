export const SOLARA_LOADER_LABELS: Record<string, string> = {
	fabric: 'Fabric',
	neoforge: 'NeoForge',
	neo_forge: 'NeoForge',
	forge: 'Forge',
	quilt: 'Quilt',
	paper: 'Paper',
	spigot: 'Spigot',
	purpur: 'Purpur',
	bukkit: 'Bukkit',
	vanilla: 'Vanilla',
}

/**
 * Formats a Minecraft modloader identifier into a clean display label.
 */
export function formatLoaderLabel(loader: string): string {
	return SOLARA_LOADER_LABELS[loader] ?? loader.charAt(0).toUpperCase() + loader.slice(1)
}
