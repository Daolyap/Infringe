class_name DevMenuHook
extends RefCounted
## Null-safe way to add dev menu entries (see scripts/dev/dev_menu.gd). Does
## nothing when the DevMenu autoload isn't there (release builds, tools run
## with -s, the editor), so gameplay scripts can always call it:
##
##     DevMenuHook.action(self, "Kodama", "Appear now", force_appear)
##
## `from` is any node in the scene tree (used to find the autoload).


static func menu(from: Node) -> Node:
	if from == null or not from.is_inside_tree():
		return null
	return from.get_tree().root.get_node_or_null(^"DevMenu")


static func action(from: Node, section: String, label: String, fn: Callable, help := "") -> void:
	var m := menu(from)
	if m:
		m.action(section, label, fn, help, from)


## `default` (optional): what the row's reset button restores. Left out, it
## is the getter's value now.
static func toggle(from: Node, section: String, label: String, getter: Callable, setter: Callable,
		help := "", default: Variant = null) -> void:
	var m := menu(from)
	if m:
		m.toggle(section, label, getter, setter, help, default, from)


static func slider(from: Node, section: String, label: String, getter: Callable, setter: Callable,
		min_v: float, max_v: float, step := 0.01, help := "", default: Variant = null) -> void:
	var m := menu(from)
	if m:
		m.slider(section, label, getter, setter, min_v, max_v, step, help, default, from)


static func choice(from: Node, section: String, label: String, options: Variant, fn: Callable, help := "") -> void:
	var m := menu(from)
	if m:
		m.choice(section, label, options, fn, help, from)


static func is_open(from: Node) -> bool:
	var m := menu(from)
	return m != null and m.is_open()


static func say(from: Node, text: String) -> void:
	var m := menu(from)
	if m:
		m.say(text)
	else:
		print("[dev] ", text)
