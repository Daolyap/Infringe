class_name Profile
extends RefCounted
## The player's profile (PLAN D11): versioned JSON in user://. Holds
## corruption (it follows you between sessions) and best scenario scores.
## Tests switch `enabled` off so they never touch a real profile.

const PATH := "user://infringe_profile.json"
const VERSION := 1

static var enabled := true


static func read() -> Dictionary:
	var prof := {"version": VERSION, "best": {}, "morality": {}}
	if not enabled or not FileAccess.file_exists(PATH):
		return prof
	var d: Variant = JSON.parse_string(FileAccess.get_file_as_string(PATH))
	if d is Dictionary:
		prof.merge(d, true)
	return _migrate(prof)


static func write(prof: Dictionary) -> void:
	if not enabled:
		return
	prof["version"] = VERSION
	var f := FileAccess.open(PATH, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify(prof, "\t"))
		f.close()


## One step per version bump (none yet).
static func _migrate(prof: Dictionary) -> Dictionary:
	return prof
