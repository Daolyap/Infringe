class_name DebugHook
extends RefCounted
## Null-safe access to the `Debug` autoload (DebugMenu). Gameplay code calls
## these freely; they do nothing in tool runs or exports without the menu.


static func menu(from: Node) -> DebugMenu:
	if from == null or not from.is_inside_tree():
		return null
	return from.get_tree().root.get_node_or_null(^"Debug") as DebugMenu


static func button(from: Node, section: String, label: String, fn: Callable) -> void:
	var m := menu(from)
	if m:
		m.button(from, section, label, fn)


static func toggle(from: Node, section: String, label: String, getter: Callable, setter: Callable) -> void:
	var m := menu(from)
	if m:
		m.toggle(from, section, label, getter, setter)


static func pick(from: Node, section: String, label: String, options: Variant, fn: Callable) -> void:
	var m := menu(from)
	if m:
		m.pick(from, section, label, options, fn)


static func is_open(from: Node) -> bool:
	var m := menu(from)
	return m != null and m.is_open()


static func say(from: Node, text: String) -> void:
	var m := menu(from)
	if m:
		m.say(text)
	else:
		print("[debug] ", text)
