// Optional display choices. A restricted WebView must still be able to launch games.
export function readPreference(key: string) {
	try {
		return localStorage.getItem(key)
	} catch {
		return null
	}
}

export function savePreference(key: string, value: string) {
	try {
		localStorage.setItem(key, value)
		return true
	} catch {
		return false
	}
}
