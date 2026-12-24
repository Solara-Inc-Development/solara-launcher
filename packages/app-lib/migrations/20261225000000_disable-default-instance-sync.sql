-- New instances must start completely brand new and isolated by default.
-- Disable automatic syncing/copying of controls/game options, command history,
-- multiplayer server lists, creative hotbars, screenshots, resource packs,
-- and data packs between instances. Users can still opt in manually later.
UPDATE sync_feature_settings
SET globally_enabled = 0, new_instance_default = 0
WHERE feature IN (
	'game_options',
	'command_history',
	'multiplayer_servers',
	'creative_hotbars',
	'screenshots',
	'resource_packs',
	'data_packs'
);

UPDATE instance_sync_preferences
SET enabled = 0
WHERE feature IN (
	'game_options',
	'command_history',
	'multiplayer_servers',
	'creative_hotbars',
	'screenshots',
	'resource_packs',
	'data_packs'
);
