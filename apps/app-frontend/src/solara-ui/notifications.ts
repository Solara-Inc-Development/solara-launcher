import type { Component } from 'vue'

import { createContext } from './context'

export interface SolaraNotificationButton {
	label: string
	action: () => void | Promise<void>
	icon?: Component
	color?: 'brand' | 'red' | 'orange' | 'green' | 'blue' | 'standard'
	keepOpen?: boolean
}

export interface SolaraNotification {
	id: string | number
	title?: string
	text?: string
	type?: 'error' | 'warning' | 'success' | 'info' | 'neutral'
	errorCode?: string
	count?: number
	autoCloseMs?: number | null
	timer?: ReturnType<typeof setTimeout>
	supportData?: Record<string, unknown>
	containerClass?: string
	noIcon?: boolean
	buttons?: SolaraNotificationButton[]
	dismissible?: boolean
	copyable?: boolean
}

export type SolaraNotificationPanelLocation = 'left' | 'right'

/**
 * Structural contract for Solara's desktop notification manager.
 * Allows migrating all consumers independently from legacy provider classes.
 */
export interface SolaraNotificationManager {
	getNotifications(): SolaraNotification[]
	getNotificationLocation(): SolaraNotificationPanelLocation
	setNotificationLocation(location: SolaraNotificationPanelLocation): void
	addNotification: (notification: Partial<SolaraNotification>) => SolaraNotification
	handleError: (error: Error) => void
	removeNotification: (id: string | number) => SolaraNotification | undefined
	removeNotificationByIndex: (index: number) => SolaraNotification | null
	clearAllNotifications: () => void
	setNotificationTimer: (notification: SolaraNotification) => void
	stopNotificationTimer: (notification: SolaraNotification) => void
}

export const [injectNotificationManager, provideNotificationManager] =
	createContext<SolaraNotificationManager>('root', 'notificationManager')
