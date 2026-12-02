class_name InputSetup
extends RefCounted
## Default bindings (PLAN D17), made in code so the project file stays
## readable and tests can call ensure() without the main scene. Remapping
## (settings) will overwrite these from user settings later.

const KEYS := {
	"move_forward": [KEY_W], "move_back": [KEY_S], "move_left": [KEY_A], "move_right": [KEY_D],
	"jump": [KEY_SPACE], "sprint": [KEY_SHIFT], "crouch": [KEY_CTRL, KEY_C],
	"grab": [KEY_F], "power_1": [KEY_1], "power_2": [KEY_2], "power_3": [KEY_3],
	"power_4": [KEY_4], "power_5": [KEY_5], "power_6": [KEY_6], "power_7": [KEY_7], "power_8": [KEY_8],
	"power_9": [KEY_9], "power_10": [KEY_0], "time_bend": [KEY_T], "absorb": [KEY_Q], "power_wheel": [KEY_R],
	"interact": [KEY_E], "disguise": [KEY_H], "dodge": [KEY_V, KEY_ALT], "spawn_menu": [KEY_TAB], "slow_motion": [KEY_Z], "tuning_panel": [KEY_F2],
	"perf_overlay": [KEY_F3], "pause": [KEY_ESCAPE],
}
const MOUSE := {"primary": MOUSE_BUTTON_LEFT, "secondary": MOUSE_BUTTON_RIGHT}
const PAD_BUTTONS := {
	"jump": JOY_BUTTON_A, "crouch": JOY_BUTTON_B, "grab": JOY_BUTTON_X, "absorb": JOY_BUTTON_Y,
	"sprint": JOY_BUTTON_LEFT_STICK, "power_wheel": JOY_BUTTON_LEFT_SHOULDER, "pause": JOY_BUTTON_START,
}
const PAD_AXES := {
	"move_forward": [JOY_AXIS_LEFT_Y, -1.0], "move_back": [JOY_AXIS_LEFT_Y, 1.0],
	"move_left": [JOY_AXIS_LEFT_X, -1.0], "move_right": [JOY_AXIS_LEFT_X, 1.0],
	"look_up": [JOY_AXIS_RIGHT_Y, -1.0], "look_down": [JOY_AXIS_RIGHT_Y, 1.0],
	"look_left": [JOY_AXIS_RIGHT_X, -1.0], "look_right": [JOY_AXIS_RIGHT_X, 1.0],
	"primary": [JOY_AXIS_TRIGGER_RIGHT, 1.0], "secondary": [JOY_AXIS_TRIGGER_LEFT, 1.0],
}


static func ensure() -> void:
	for action: String in KEYS:
		_add(action)
		for k: int in KEYS[action]:
			var e := InputEventKey.new()
			e.physical_keycode = k as Key
			InputMap.action_add_event(action, e)
	for action: String in MOUSE:
		_add(action)
		var m := InputEventMouseButton.new()
		m.button_index = MOUSE[action]
		InputMap.action_add_event(action, m)
	for action: String in PAD_BUTTONS:
		_add(action)
		var b := InputEventJoypadButton.new()
		b.button_index = PAD_BUTTONS[action]
		InputMap.action_add_event(action, b)
	for action: String in PAD_AXES:
		_add(action)
		var a := InputEventJoypadMotion.new()
		a.axis = PAD_AXES[action][0]
		a.axis_value = PAD_AXES[action][1]
		InputMap.action_add_event(action, a)


static func _add(action: String) -> void:
	if not InputMap.has_action(action):
		InputMap.add_action(action, 0.2)
