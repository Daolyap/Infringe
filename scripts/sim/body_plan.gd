class_name BodyPlan
extends RefCounted
## A body's segments as exported by pipeline/blender/cut_body.py
## (assets/bodies/<variant>/<variant>.body.json). Model space is Godot's
## (Y up, metres); the character faces +Z.

var variant: String
var tallyman := false
var mass := 0.0
## name -> Dictionary (bones, main_bone, parent, mass, bone_radius, shape, joint)
var segments: Dictionary = {}
## Parent-first order.
var order: PackedStringArray = []
var children: Dictionary = {}

static var _cache: Dictionary = {}


static func load_variant(p_variant: String) -> BodyPlan:
	if _cache.has(p_variant):
		return _cache[p_variant]
	var path := "res://assets/bodies/%s/%s.body.json" % [p_variant, p_variant]
	var d: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
	assert(typeof(d) == TYPE_DICTIONARY, "BodyPlan: can't read " + path)
	var plan := BodyPlan.new()
	plan.variant = p_variant
	plan.tallyman = bool(d.get("tallyman", false))
	plan.mass = float(d["mass"])
	plan.segments = d["segments"]
	for s: String in plan.segments:
		plan.children[s] = PackedStringArray()
	for s: String in plan.segments:
		var p: Variant = plan.segments[s]["parent"]
		if p != null:
			var kids: PackedStringArray = plan.children[p]
			kids.append(s)
			plan.children[p] = kids
	var stack: Array[String] = []
	for s: String in plan.segments:
		if plan.segments[s]["parent"] == null:
			stack.append(s)
	while not stack.is_empty():
		var s: String = stack.pop_front()
		plan.order.append(s)
		for c in plan.children[s]:
			stack.append(c)
	_cache[p_variant] = plan
	return plan


func parent_of(seg: String) -> String:
	var p: Variant = segments[seg]["parent"]
	return "" if p == null else String(p)


## seg and everything attached below it.
func subtree(seg: String) -> PackedStringArray:
	var out := PackedStringArray([seg])
	var i := 0
	while i < out.size():
		for c in children[out[i]]:
			out.append(c)
		i += 1
	return out


func segment_mass(seg: String) -> float:
	return float(segments[seg]["mass"])


static func v3(a: Array) -> Vector3:
	return Vector3(a[0], a[1], a[2])
