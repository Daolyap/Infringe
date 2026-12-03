class_name AnimRig
extends RefCounted
## Motion-captured movement (M5): samples the retargeted Mixamo clips
## (assets/anim/mpfb_clips.glb, made by pipeline/blender/retarget_mixamo.py)
## and blends them per tick: locomotion by speed and direction (idle, walk,
## run, back, strafes) in one shared phase so the feet don't slide between
## clips; crouch over it; one-shot actions (attacks, hit reactions, getting
## up, a lever) on top, full body or upper body only, stretched to the game's
## timing. The result is per-segment model-space rotations (`r`, as BodyPoser
## composes them) and a hip offset (`root`), so any body variant can wear it.
##
## Deterministic: no AnimationTree, no clock but step(dt).

const LIB := "res://assets/anim/mpfb_clips.glb"
const DATA := "res://data/animations.json"
## Bones sampled (the chains down to every segment's main bone; fingers aren't).
const CHAIN := ["Root", "pelvis", "spine_01", "spine_02", "spine_03", "neck_01", "head",
	"clavicle_l", "upperarm_l", "lowerarm_l", "hand_l", "clavicle_r", "upperarm_r", "lowerarm_r", "hand_r",
	"thigh_l", "calf_l", "foot_l", "ball_l", "thigh_r", "calf_r", "foot_r", "ball_r"]
const UPPER := ["spine_02", "spine_03", "neck_01", "head", "clavicle_l", "upperarm_l", "lowerarm_l", "hand_l",
	"clavicle_r", "upperarm_r", "lowerarm_r", "hand_r"]

static var _clips: Dictionary = {}       # name -> Animation
static var _tracks: Dictionary = {}      # name -> {bone: rotation track index, "_pos": pelvis position track}
static var _rest_local: Dictionary = {}  # bone -> Transform3D (parent space)
static var _rest_global: Dictionary = {} # bone -> Transform3D (skeleton space)
static var _parent: Dictionary = {}      # bone -> parent bone ("" for the root)
static var _data: Dictionary = {}
static var _loaded := false

var plan: BodyPlan
var role: Dictionary = {}
var set_name := "plain"
## Outputs, refreshed by step().
var r: Dictionary = {}
var root := Vector3.ZERO
## Scale of this body against the rig (hip height), for the hip offset.
var scale := 1.0

var _move := Vector2.ZERO  # (strafe right +, forward +) m/s
var _crouch := 0.0
var _phase := 0.0
var _idle_t := 0.0
var _idle_clip := ""
var _walk_variant := "walk"
var _action := ""
var _action_t := 0.0
var _action_len := 1.0
var _action_rate := 1.0
var _action_mask := "full"
var _action_w := 0.0
var _action_fade := 0.12
var _action_hold := false
var _seg_bone: Dictionary = {}


static func available() -> bool:
	_load()
	return not _clips.is_empty()


static func clip_names() -> PackedStringArray:
	_load()
	return PackedStringArray(_clips.keys())


static func _load() -> void:
	if _loaded:
		return
	_loaded = true
	if FileAccess.file_exists(DATA):
		_data = JSON.parse_string(FileAccess.get_file_as_string(DATA))
	if not ResourceLoader.exists(LIB):
		return
	var scene: Node = (load(LIB) as PackedScene).instantiate()
	var skel: Skeleton3D = scene.find_children("*", "Skeleton3D", true, false)[0]
	for i in skel.get_bone_count():
		var n := skel.get_bone_name(i)
		var p := skel.get_bone_parent(i)
		_parent[n] = skel.get_bone_name(p) if p >= 0 else ""
		_rest_local[n] = skel.get_bone_rest(i)
		_rest_global[n] = skel.get_bone_global_rest(i)
	var ap: AnimationPlayer = scene.find_children("*", "AnimationPlayer", true, false)[0]
	var loops: Array = _data.get("loop", [])
	for name: String in ap.get_animation_list():
		var a := ap.get_animation(name)
		var t := {}
		for i in a.get_track_count():
			var path := String(a.track_get_path(i))
			var bone := path.get_slice(":", 1)
			if a.track_get_type(i) == Animation.TYPE_ROTATION_3D:
				t[bone] = i
			elif a.track_get_type(i) == Animation.TYPE_POSITION_3D and bone == "pelvis":
				t["_pos"] = i
		_clips[name] = a
		_tracks[name] = t
		a.loop_mode = Animation.LOOP_LINEAR if loops.has(name) else Animation.LOOP_NONE
	scene.free()


func _init(p_plan: BodyPlan, p_role: String, rest_pelvis_y := -1.0) -> void:
	_load()
	plan = p_plan
	role = (_data.get("roles", {}) as Dictionary).get(p_role, {})
	set_name = String(role.get("set", "plain"))
	for seg in plan.order:
		_seg_bone[seg] = String(plan.segments[seg].get("main_bone", seg))
	if rest_pelvis_y > 0.0 and _rest_global.has("pelvis"):
		scale = rest_pelvis_y / maxf((_rest_global["pelvis"] as Transform3D).origin.y, 0.1)
	var idles: Array = _set_def().get("idle", ["idle"])
	_idle_clip = _pick(idles)
	_idle_t = FxRng.randf() * 4.0
	_phase = FxRng.randf()
	if _set_def().has("walk_2") and FxRng.randf() < 0.5:
		_walk_variant = "walk_2"


func _set_def(name := "") -> Dictionary:
	return ((_data.get("sets", {}) as Dictionary).get(name if name != "" else set_name, {}) as Dictionary)


func _pick(list: Array) -> String:
	var ok := list.filter(func(c: Variant) -> bool: return _clips.has(String(c)))
	return String(ok[int(FxRng.randf() * ok.size()) % ok.size()]) if not ok.is_empty() else ""


## Local velocity: x = strafe (right +), y = forward (+), m/s; crouch 0..1.
func set_move(local_vel: Vector2, crouch := 0.0) -> void:
	_move = local_vel
	_crouch = clampf(crouch, 0.0, 1.0)


## Change role (a new weapon): its locomotion set and its actions.
func set_role(p_role: String) -> void:
	var r2: Dictionary = (_data.get("roles", {}) as Dictionary).get(p_role, {})
	if r2.is_empty() or r2 == role:
		return
	role = r2
	set_locomotion(String(role.get("set", "plain")))


func set_locomotion(p_set: String) -> void:
	if p_set != set_name and not _set_def(p_set).is_empty():
		set_name = p_set
		_idle_clip = _pick(_set_def().get("idle", ["idle"]))


## A different idle from the set (people standing about shift and look round).
func reroll_idle() -> void:
	_idle_clip = _pick(_set_def().get("idle", ["idle"]))
	_idle_t = 0.0


## Play a one-shot: `what` is a role action ("attack", "hit", "get_up", ...) or
## a clip name. duration > 0 stretches it to fit; hold keeps the last frame.
func play(what: String, duration := -1.0, mask := "full", fade := 0.12, hold := false) -> String:
	var clip := what if _clips.has(what) else _pick(role.get(what, []))
	if clip == "":
		return ""
	_action = clip
	_action_t = 0.0
	_action_len = (_clips[clip] as Animation).length
	_action_rate = _action_len / duration if duration > 0.0 else 1.0
	_action_mask = mask
	_action_fade = fade
	_action_hold = hold
	return clip


func stop_action() -> void:
	_action_hold = false
	_action_t = _action_len


func acting() -> bool:
	return _action != "" and (_action_t < _action_len or _action_hold)


func step(dt: float) -> void:
	if _clips.is_empty():
		return
	var poses: Array = []  # [weight, {bone: Quaternion}, pelvis Vector3 or null, mask]
	var spd := _move.length()
	var st := _set_def()
	var walk: Array = st.get(_walk_variant, st.get("walk", ["walk", 1.4]))
	var run: Array = st.get("run", walk)
	var walk_v := float(walk[1])
	var run_v := float(run[1])
	# Forward blend between walk and run (and sprint past the run), by speed.
	var fwd := maxf(_move.y, 0.0)
	var back := maxf(-_move.y, 0.0)
	var right := maxf(_move.x, 0.0)
	var left := maxf(-_move.x, 0.0)
	var total := fwd + back + right + left
	var moving := clampf(spd / maxf(walk_v * 0.5, 0.05), 0.0, 1.0)
	var run_k := clampf((spd - walk_v) / maxf(run_v - walk_v, 0.1), 0.0, 1.0)
	var pace := lerpf(walk_v, run_v, run_k)
	var dom: String = String(walk[0]) if run_k < 0.5 else String(run[0])
	var dom_len := (_clips[dom] as Animation).length if _clips.has(dom) else 1.0
	_phase = fposmod(_phase + dt * (spd / maxf(pace, 0.1)) / maxf(dom_len, 0.1), 1.0)
	_idle_t += dt
	if moving < 1.0 and _idle_clip != "":
		poses.append([1.0 - moving, _sample(_idle_clip, fposmod(_idle_t, (_clips[_idle_clip] as Animation).length)), "full"])
	if moving > 0.0 and total > 0.0:
		var dirs := [[fwd, ""], [back, "back"], [left, "left"], [right, "right"]]
		for d: Array in dirs:
			var w := moving * float(d[0]) / total
			if w <= 0.001:
				continue
			if String(d[1]) == "":
				if 1.0 - run_k > 0.001:
					poses.append([w * (1.0 - run_k), _sample_phase(String(walk[0])), "full"])
				if run_k > 0.001:
					poses.append([w * run_k, _sample_phase(String(run[0])), "full"])
			else:
				var c: Array = st.get(String(d[1]), walk)
				poses.append([w, _sample_phase(String(c[0])), "full"])
	var base := _blend(poses)
	# Crouch: blend toward the crouch set's pose.
	if _crouch > 0.01 and set_name != "crouch":
		var cs := _set_def("crouch")
		var cposes: Array = []
		if moving < 1.0:
			cposes.append([1.0 - moving, _sample(String((cs.get("idle", ["crouch_idle"]) as Array)[0]), fposmod(_idle_t, 3.0)), "full"])
		if moving > 0.0:
			cposes.append([moving, _sample_phase(String((cs.get("walk", ["crouch_walk"]) as Array)[0])), "full"])
		base = _mix(base, _blend(cposes), _crouch, "full")
	# The one-shot on top, faded in and out.
	if _action != "":
		_action_t += dt * _action_rate
		var t := minf(_action_t, _action_len - 0.001)
		var fade_in := clampf(_action_t / maxf(_action_fade * _action_rate, 0.001), 0.0, 1.0)
		var fade_out := 1.0 if _action_hold else clampf((_action_len - _action_t) / maxf(0.2 * _action_rate, 0.001), 0.0, 1.0)
		_action_w = minf(fade_in, fade_out)
		if _action_w > 0.001:
			base = _mix(base, _sample(_action, t), _action_w, _action_mask)
		if _action_t >= _action_len and not _action_hold:
			_action = ""
	_output(base)


func _sample_phase(clip: String) -> Dictionary:
	if not _clips.has(clip):
		return {}
	return _sample(clip, _phase * (_clips[clip] as Animation).length)


## Local rotations (and the pelvis position) of one clip at time t.
func _sample(clip: String, t: float) -> Dictionary:
	var a: Animation = _clips.get(clip)
	if a == null:
		return {}
	var tr: Dictionary = _tracks[clip]
	var out := {}
	for b: String in CHAIN:
		if tr.has(b):
			out[b] = a.rotation_track_interpolate(int(tr[b]), t)
	if tr.has("_pos"):
		out["_pos"] = a.position_track_interpolate(int(tr["_pos"]), t)
	return out


## Weighted blend of local poses (quaternions aligned to the first).
func _blend(poses: Array) -> Dictionary:
	if poses.is_empty():
		return {}
	if poses.size() == 1:
		return poses[0][1]
	var out := {}
	var wsum := 0.0
	for p: Array in poses:
		wsum += float(p[0])
	for b: String in CHAIN:
		var acc := Quaternion(0, 0, 0, 0)
		var ref := Quaternion.IDENTITY
		var have := false
		for p: Array in poses:
			var d: Dictionary = p[1]
			if not d.has(b):
				continue
			var q: Quaternion = d[b]
			if not have:
				ref = q
				have = true
			if q.dot(ref) < 0.0:
				q = -q
			acc += q * (float(p[0]) / maxf(wsum, 1e-5))
		if have:
			out[b] = acc.normalized()
	var pos := Vector3.ZERO
	var pw := 0.0
	for p: Array in poses:
		var d: Dictionary = p[1]
		if d.has("_pos"):
			pos += (d["_pos"] as Vector3) * float(p[0])
			pw += float(p[0])
	if pw > 0.0:
		out["_pos"] = pos / pw
	return out


func _mix(a: Dictionary, b: Dictionary, w: float, mask: String) -> Dictionary:
	if b.is_empty():
		return a
	if a.is_empty():
		return b
	var out := a.duplicate()
	for bone: String in CHAIN:
		if mask == "upper" and not UPPER.has(bone):
			continue
		if b.has(bone):
			out[bone] = (a.get(bone, b[bone]) as Quaternion).slerp(b[bone], w)
	if mask == "full" and b.has("_pos"):
		out["_pos"] = (a.get("_pos", b["_pos"]) as Vector3).lerp(b["_pos"], w)
	return out


## Local pose -> per-segment model-space rotations (BodyPoser's `r`) and the hip offset.
func _output(local: Dictionary) -> void:
	var g := {}
	for b: String in CHAIN:
		if not _rest_local.has(b):
			continue
		var rl: Transform3D = _rest_local[b]
		var lt := Transform3D(Basis(local[b]) if local.has(b) else rl.basis, rl.origin)
		if b == "pelvis" and local.has("_pos"):
			lt.origin = local["_pos"]
		var par := String(_parent.get(b, ""))
		g[b] = (g[par] as Transform3D) * lt if g.has(par) else lt
	var world := {}
	r = {}
	for seg in plan.order:
		var bone: String = _seg_bone[seg]
		if not g.has(bone):
			continue
		var w := (g[bone] as Transform3D).basis.orthonormalized() * (_rest_global[bone] as Transform3D).basis.orthonormalized().inverse()
		world[seg] = w
		var parent := plan.parent_of(seg)
		r[seg] = w * (world[parent] as Basis).inverse() if world.has(parent) else w
	if g.has("pelvis"):
		root = ((g["pelvis"] as Transform3D).origin - (_rest_global["pelvis"] as Transform3D).origin) * scale
		root.x = 0.0
		root.z = 0.0
