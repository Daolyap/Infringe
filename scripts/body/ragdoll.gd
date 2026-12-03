class_name Ragdoll
extends Node3D
## A severable, physically simulated person (PLAN D5).
##
## One SegmentBody (RigidBody3D) per segment, joined by Generic6DOF joints with
## anatomical limits. The skinned glTF body is driven from those bodies every
## frame. While alive, an "active ragdoll" holds a standing pose by torques
## toward a target pose plus support at the pelvis; hits knock strength out of
## it (stagger, limp, buckle), death drops it to nothing.
##
## Severing removes one joint. The cut-off part gets its own copy of the visual
## (the meshes are shared resources), showing only its segments and the stump
## cap on its side; the original hides those segments and shows its own cap.

## A blow on an armoured body (meta "armour"), at full energy.
signal armoured_hit(seg: String, energy: float, point: Vector3)
signal hit_taken(segment: String, energy: float, point: Vector3, dir: Vector3)
signal bone_broken(segment: String)
signal severed(segment: String, piece: Node3D)
## A segment destroyed outright by an overwhelming hit (`point`, `dir` of the blow).
signal burst(segment: String, point: Vector3, dir: Vector3, energy: float)
## A body part hit something hard (a wall, the floor, another body) at `speed`
## m/s: `normal` points from the surface into the body (sign may vary: compare
## with absf of dot products).
signal impacted(segment: String, energy: float, point: Vector3, normal: Vector3, speed: float)
signal died
signal wounded(segment: String, point: Vector3, dir: Vector3, energy: float, kind: int)
## Knocked flat and able to rise: the AI plays a getting-up clip.
signal wants_get_up
## Hurt too badly to stand (a leg or arm gone, legs broken, or heavy damage)
## but not dead yet: down for good, writhing and crawling while bleeding out.
signal crippled

## Wound kinds (match shaders/wound_layers.gdshader).
const ENTRY := 0
const EXIT := 1
const BLUNT := 2
const TEAR := 3
const MAX_WOUNDS := 16

const GLB := "res://assets/bodies/%s/%s.glb"
const ROOT_SEG := "torso_lower"

## The body every spawn uses unless told otherwise.
const DEFAULT_VARIANT := "townsperson"
## Modern adult civilians (pipeline/blender/make_body.py, civ_*).
const CIVILIANS := ["civ_m_casual", "civ_f_casual", "civ_m_office", "civ_f_sport",
	"civ_m_heavy", "civ_f_office", "civ_m_old", "civ_f_casual2"]


## A random civilian body type (cosmetic choice: FxRng unless a seed is given).
static func random_civilian(rng: RandomNumberGenerator = null) -> String:
	var i := rng.randi() % CIVILIANS.size() if rng else int(FxRng.randf() * CIVILIANS.size()) % CIVILIANS.size()
	return CIVILIANS[i]

var variant := DEFAULT_VARIANT
var plan: BodyPlan
var damage: BodyDamage
var bodies: Dictionary = {}       ## seg -> SegmentBody
var joints: Dictionary = {}       ## child seg -> Generic6DOFJoint3D
var rest_body: Dictionary = {}    ## seg -> Transform3D, model space
var target_body: Dictionary = {}  ## seg -> Transform3D, model space (standing pose)
var seg_strength: Dictionary = {} ## seg -> 0..1 muscle in that segment
var strength := 1.0               ## overall muscle 0..1
var visuals: Array[Dictionary] = []  ## {node, skeleton, segs: Dictionary, offsets: Array[Transform3D], drivers: PackedStringArray}
var home := Transform3D.IDENTITY  ## where the body stands (world), yaw only
var _settle_acc := 0.0
var _knocked_out := 0.0  ## seconds left fully limp (thrown, held): no muscle, no pull home
## While > 0 (seconds), impacts hit `impact_boost` times harder: a body hurled by
## a super is carrying the whole of itself into the wall, not one limb's mass.
var impact_boost := 1.0
var _boost_t := 0.0
## Pose parameters for the active ragdoll's target (see BodyPoser); AI sets these.
var pose_params := {}
## 0..1: how hard the support holds the pelvis over `home` horizontally (walking bodies need 1).
var follow := 0.25
var poser: BodyPoser
var _dying := 0.0
var _calm := 0.0
var _dead_time := 0.0
## Impulses for bodies that were frozen this tick: applied once physics has them back.
var _pending_impulses: Array = []
## True once a corpse has settled and its bodies are frozen (static cover, no physics cost).
var frozen := false
## Caught on a conveyor hook (or pinned by bolts): must not freeze mid-air.
var hooked := false
## Was the last round to strike this body an echo's? (Kill camera crossfire.)
var last_hit_echo := false
var pinned_parts: PackedStringArray = []
## M5: a healthy body driven by motion capture is KINEMATIC: every segment
## follows the animated pose exactly (no motors holding up a ragdoll). A hit
## makes it physical: it staggers where it was struck while the motors chase
## the animated pose, and once it has its feet again it blends back onto the
## animation. Knocked flat, it asks to get up (wants_get_up).
var kinematic := false
var _kin_blend := 1.0
var _phys_t := 0.0
var _down_t := 0.0
var _kin_vel: Dictionary = {}
## Dying (owner: "people are either dead or alive, no struggling on the
## floor"): see `crippled`. Bleeds out over `_bleed_life` seconds.
var dying := false
var _bleed_life := 0.0
var _writhe_t := 0.0
var _crawl_t := 0.0
var _cripple_check := 0
## Where the danger is (the crawl goes away from it).
var crawl_from := Vector3.INF
## Animation LOD (owner: lag with a city full of people): a healthy body
## far away or behind you is posed and driven every `lod_every` ticks, not
## every tick (1 near, 2 mid, 4 far, doubled out of view). Its AI animates
## at the same rate (Civilian). Re-judged every ~20 ticks.
var lod_every := 1
var _lod_phase := 0
var _lod_dt := 0.0
var _lod_judge := 0
var _vis_dirty := true
## Collision exceptions with corpses this body spawned inside; dropped after a
## second, once it has stood clear (corpses are cover, never ghosts).
var _spawn_exceptions: Array = []
var _spawn_exception_t := 0.0
var _skel_rest: Array[Transform3D] = []
var _bone_seg: PackedStringArray = []
var _bone_order: PackedInt32Array = []
var _physics_root: Node3D
## seg -> Array of {p: local pos, d: local dir, r: radius, k: kind} in the segment body's frame.
var wounds: Dictionary = {}
var _last_hit := [Vector3.ZERO, Vector3.ZERO, 0.0]  ## point, dir, J of the latest take_hit
## 0 fresh .. 1 dry: darkens with every rewind the body lies through.
var blood_age := 0.0
var _shared_mats := {}
## This person's look (clothing, skin, hair tints): every piece of them uses it.
var look_seed := 0
## Tints that replace the random ones (a uniform: police wear navy).
var look_override := {}
## Voxel people: the body's block meshes and carving (null = realistic body).
var flesh: VoxelFlesh = null
var _wounds_dirty := false

static var _scenes: Dictionary = {}


## `setup`: "role" (meta, read by Conscience and Crowd) and "look" (look_override),
## applied before the body is built and registered.
static func spawn(parent: Node, p_variant: String, xf: Transform3D, setup := {}) -> Ragdoll:
	var r := Ragdoll.new()
	r.variant = p_variant
	if setup.has("role"):
		r.set_meta("role", setup["role"])
	if setup.has("look"):
		r.look_override = setup["look"]
	if setup.has("look_seed"):
		r.look_seed = int(setup["look_seed"])
	r.name = "Ragdoll_%s" % p_variant
	parent.add_child(r)
	r.global_transform = xf
	r.build()
	return r


static var _bare: Dictionary = {}


## The body scene without its meshes (skeleton and nodes only): voxel people
## read only the rest data, and instancing ~40 skinned meshes was most of a
## spawn (~6 ms here).
static func bare_scene_for(p_variant: String) -> PackedScene:
	if not _bare.has(p_variant):
		var root: Node = scene_for(p_variant).instantiate()
		for mi in root.find_children("*", "MeshInstance3D", true, false):
			mi.get_parent().remove_child(mi)
			mi.free()
		var ps := PackedScene.new()
		_own(root, root)
		ps.pack(root)
		root.free()
		_bare[p_variant] = ps
	return _bare[p_variant]


static func _own(n: Node, root: Node) -> void:
	for c in n.get_children():
		c.owner = root
		_own(c, root)


static func scene_for(p_variant: String) -> PackedScene:
	if not _scenes.has(p_variant):
		_scenes[p_variant] = load(GLB % [p_variant, p_variant])
	return _scenes[p_variant]


## `register`: hook up blood, gibs, hit pause, guts and the corpse keeper.
## A restored corpse registers only after it has been put back together, so
## rebuilding it sprays no blood.
func build(register := true) -> void:
	plan = BodyPlan.load_variant(variant)
	damage = BodyDamage.new(plan)
	add_to_group("ragdolls")
	home = Transform3D(Basis(Vector3.UP, global_transform.basis.get_euler().y), global_transform.origin)
	_physics_root = Node3D.new()
	_physics_root.name = "Physics"
	add_child(_physics_root)
	_physics_root.top_level = true
	_physics_root.global_transform = Transform3D.IDENTITY
	var _p0 := Prof.t0()
	var main := _add_visual(PackedStringArray(plan.order))
	Prof.add("rd.add_visual", _p0)
	_p0 = Prof.t0()
	_read_skeleton(main["skeleton"])
	for seg in plan.order:
		rest_body[seg] = _rest_transform(seg)
		seg_strength[seg] = 1.0
	var jp := {}
	for seg in plan.order:
		jp[seg] = _joint_pos(seg)
	poser = BodyPoser.new(plan, jp)
	_compute_target_pose()
	Prof.add("rd.rest", _p0)
	_p0 = Prof.t0()
	_finish_visual(main)
	Prof.add("rd.finish_visual", _p0)
	_p0 = Prof.t0()
	if VoxelFlesh.enabled():
		# Voxel people (VoxelFlesh): the skinned visual is only read for its
		# rest data; each segment draws as its own block mesh.
		flesh = VoxelFlesh.new(self)
		(main["node"] as Node3D).visible = false
	elif Tuning.number("body.merge_intact", 1.0) > 0.5:
		_merge_intact(main)
	Prof.add("rd.merge", _p0)
	_p0 = Prof.t0()
	for seg in plan.order:
		_make_body(seg)
	Prof.add("rd.bodies", _p0)
	_p0 = Prof.t0()
	for seg in plan.order:
		if plan.parent_of(seg) != "":
			_make_joint(seg)
	Prof.add("rd.joints", _p0)
	_p0 = Prof.t0()
	if flesh:
		flesh.attach(_look())
	Prof.add("rd.flesh", _p0)
	_p0 = Prof.t0()
	_collision_exceptions()
	_ignore_corpses_underfoot()
	Prof.add("rd.exceptions", _p0)
	_p0 = Prof.t0()
	if register:
		register_systems()
	Prof.add("rd.register", _p0)


## The person's look (BodyLook.variation by look_seed, real skin on civilians
## and rivals, look_override on top).
func _look() -> Dictionary:
	var look := BodyLook.variation(look_seed)
	if variant.begins_with("civ_") or variant.begins_with("rival_"):
		look["skin"] = Color(1, 1, 1)
	look.merge(look_override, true)
	return look


func register_systems() -> void:
	if is_inside_tree():
		for group in ["blood_system", "gibs", "hitstop", "viscera", "corpse_keeper", "crowd", "conscience", "voices"]:
			var sys := get_tree().get_first_node_in_group(group)
			if sys:
				sys.register(self)


# --- Merged intact mesh ------------------------------------------------------
# An intact body is ~35 visible skinned pieces (each segment's skin and
# garments): ~35 draws, plus shadows, per person. While nothing is cut or
# wounded, it draws as ONE skinned mesh with a surface per material group
# (skin, each garment, hair, eyes...). The first wound or cut splits it back
# (unmerge), since wounds are per-segment shader state. The merged geometry
# is built once per variant and cached; materials are the body's own.

static var _merged_cache: Dictionary = {}  # variant -> {mesh: ArrayMesh, firsts: PackedStringArray}


func _merge_intact(v: Dictionary) -> void:
	var meshes: Array = v["meshes"]
	var by_name := {}
	for mi: MeshInstance3D in meshes:
		by_name[String(mi.name)] = mi
	if not _merged_cache.has(variant):
		_merged_cache[variant] = _build_merged(meshes)
	var cache: Dictionary = _merged_cache[variant]
	var mesh: ArrayMesh = cache["mesh"]
	if mesh == null or mesh.get_surface_count() == 0:
		return
	var firsts: PackedStringArray = cache["firsts"]
	var any: MeshInstance3D = meshes[0]
	var m := MeshInstance3D.new()
	m.name = "Merged"
	m.mesh = mesh
	m.skin = any.skin
	any.get_parent().add_child(m)
	m.skeleton = m.get_path_to(v["skeleton"])
	for i in firsts.size():
		var src: MeshInstance3D = by_name.get(firsts[i])
		if src:
			m.set_surface_override_material(i, src.material_override if src.material_override else src.get_active_material(0))
	v["merged"] = m
	_apply_visibility(v)


## Back to separate pieces (first wound, cut or burst).
## The body's condition (wound_layers): x pale (the dead drain over
## `body.pale_s`), y charred (fire), z sick (radiation), w poisoned. Raising
## any value only (they don't heal). Splits a merged body first.
var condition := Vector4.ZERO
var _pale_t := 0.0


func set_condition(c: Vector4) -> void:
	var nc := Vector4(maxf(condition.x, c.x), maxf(condition.y, c.y), maxf(condition.z, c.z), maxf(condition.w, c.w))
	if nc.is_equal_approx(condition):
		return
	condition = nc
	if flesh:
		flesh.set_condition(condition)
	unmerge()
	for v in visuals:
		for m: ShaderMaterial in (v["wound_mats"] as Dictionary).values():
			m.set_shader_parameter("condition", condition)


func unmerge() -> void:
	for v in visuals:
		if v.has("merged"):
			if is_instance_valid(v["merged"]):
				(v["merged"] as Node).queue_free()
			v.erase("merged")
			_apply_visibility(v)


func is_merged() -> bool:
	return not visuals.is_empty() and (visuals[0] as Dictionary).has("merged")


## The pieces visible on an intact body, concatenated per material group
## (same texture and clip/cloth flags). Same skin, so bone indices carry over.
static func _build_merged(meshes: Array) -> Dictionary:
	var groups := {}  # key -> {arrays: Array, first: String}
	var order: Array[String] = []
	for mi: MeshInstance3D in meshes:
		if not mi.visible or mi.mesh == null or mi.mesh.get_surface_count() != 1:
			continue
		var mat := mi.material_override if mi.material_override else mi.get_active_material(0)
		var key := "none"
		if mat is ShaderMaterial:
			var sm := mat as ShaderMaterial
			var tex: Variant = sm.get_shader_parameter("albedo_tex")
			key = "%s/%s/%s/%s" % [str(tex.get_rid().get_id()) if tex is Texture2D else "0", str(sm.get_shader_parameter("is_cloth")), str(sm.get_shader_parameter("alpha_clip")), sm.shader.resource_path if sm.shader else ""]
		elif mat:
			key = "mat%d" % mat.get_rid().get_id()
		var arr := mi.mesh.surface_get_arrays(0)
		if not groups.has(key):
			groups[key] = {"arrays": arr, "first": String(mi.name)}
			order.append(key)
		else:
			var merged_arr: Variant = _concat(groups[key]["arrays"], arr)
			if merged_arr == null:
				continue
			groups[key]["arrays"] = merged_arr
	# Through ImporterMesh so the merged mesh gets distance LODs like the
	# imported pieces had (without them a crowd draws every body at full detail).
	var im := ImporterMesh.new()
	var firsts := PackedStringArray()
	for key in order:
		im.add_surface(Mesh.PRIMITIVE_TRIANGLES, groups[key]["arrays"])
		firsts.append(groups[key]["first"])
	im.generate_lods(25.0, 60.0, [])
	return {"mesh": im.get_mesh(), "firsts": firsts}


## a + b as one surface, or null if their formats differ (left unmerged).
static func _concat(a: Array, b: Array) -> Variant:
	var na: int = (a[Mesh.ARRAY_VERTEX] as PackedVector3Array).size()
	var nb: int = (b[Mesh.ARRAY_VERTEX] as PackedVector3Array).size()
	if (a[Mesh.ARRAY_BONES] == null) != (b[Mesh.ARRAY_BONES] == null):
		return null
	if a[Mesh.ARRAY_BONES] != null and (a[Mesh.ARRAY_BONES] as PackedInt32Array).size() / na != (b[Mesh.ARRAY_BONES] as PackedInt32Array).size() / nb:
		return null
	var out := []
	out.resize(Mesh.ARRAY_MAX)
	for i in Mesh.ARRAY_MAX:
		var x: Variant = a[i]
		var y: Variant = b[i]
		if i == Mesh.ARRAY_INDEX:
			continue
		if x == null or y == null:
			if x != null or y != null:
				# One side lacks this channel: drop it for the group.
				out[i] = null
			continue
		out[i] = x + y
	if a[Mesh.ARRAY_INDEX] != null and b[Mesh.ARRAY_INDEX] != null:
		var ib: PackedInt32Array = (b[Mesh.ARRAY_INDEX] as PackedInt32Array).duplicate()
		for k in ib.size():
			ib[k] += na
		out[Mesh.ARRAY_INDEX] = (a[Mesh.ARRAY_INDEX] as PackedInt32Array) + ib
	elif a[Mesh.ARRAY_INDEX] != null or b[Mesh.ARRAY_INDEX] != null:
		return null
	# Vertex and skin channels must stay (a mesh without them can't skin).
	if out[Mesh.ARRAY_VERTEX] == null:
		return null
	return out


# --- Setup -----------------------------------------------------------------

func _add_visual(segs: PackedStringArray) -> Dictionary:
	var _q := Prof.t0()
	var vox := flesh != null or (visuals.is_empty() and VoxelFlesh.enabled())
	Prof.add("av.enabled", _q)
	_q = Prof.t0()
	var node: Node3D = (bare_scene_for(variant) if vox else scene_for(variant)).instantiate()
	Prof.add("av.inst", _q)
	_q = Prof.t0()
	node.name = "Visual%d" % visuals.size()
	add_child(node)
	Prof.add("av.add", _q)
	var skel: Skeleton3D = node.find_children("*", "Skeleton3D", true, false)[0]
	var set := {}
	for s in segs:
		set[s] = true
	var meshes := node.find_children("*", "MeshInstance3D", true, false)
	var v := {"node": node, "skeleton": skel, "segs": set, "meshes": meshes}
	if look_seed == 0:
		look_seed = 1 + int(FxRng.randf() * 2147483000.0)
	_q = Prof.t0()
	var look := BodyLook.variation(look_seed)
	Prof.add("av.variation", _q)
	if variant.begins_with("civ_") or variant.begins_with("rival_"):
		look["skin"] = Color(1, 1, 1)  # real skin tones (a rival's suit is its skin); vary clothes and hair only
	look.merge(look_override, true)
	var _pa := Prof.t0()
	# Voxel people never show the skinned pieces (rest data only): no per-body
	# gore materials for them.
	v["wound_mats"] = {} if vox else BodyLook.apply(meshes, BodyPlan.load_variant(variant).tallyman, _shared_mats, look)
	Prof.add("rd.look_apply", _pa)
	if condition != Vector4.ZERO:
		for m: ShaderMaterial in (v["wound_mats"] as Dictionary).values():
			m.set_shader_parameter("condition", condition)
	v["by_seg"] = {}  # seg -> Array[ShaderMaterial] taking that segment's wounds
	for mi: MeshInstance3D in meshes:
		var n := String(mi.name)
		if (v["wound_mats"] as Dictionary).has(n):
			var seg: String = _mesh_info(n)[0] if plan else ""
			if seg != "":
				if not (v["by_seg"] as Dictionary).has(seg):
					v["by_seg"][seg] = []
				(v["by_seg"][seg] as Array).append(v["wound_mats"][n])
	visuals.append(v)
	if flesh:
		node.visible = false  # voxel people: pieces draw as block meshes
	return v


func _read_skeleton(skel: Skeleton3D) -> void:
	var b2s := {}
	for seg in plan.order:
		for b: String in plan.segments[seg]["bones"]:
			b2s[b] = seg
	_bone_seg.resize(skel.get_bone_count())
	_skel_rest.resize(skel.get_bone_count())
	for i in skel.get_bone_count():
		_skel_rest[i] = skel.get_bone_global_rest(i)
		var j := i
		var seg := ""
		while j >= 0:
			var n := skel.get_bone_name(j)
			if b2s.has(n):
				seg = b2s[n]
				break
			j = skel.get_bone_parent(j)
		_bone_seg[i] = seg if seg != "" else ROOT_SEG
	# Parent-first bone order.
	var done := {}
	while _bone_order.size() < skel.get_bone_count():
		for i in skel.get_bone_count():
			if done.has(i):
				continue
			var p := skel.get_bone_parent(i)
			if p < 0 or done.has(p):
				_bone_order.append(i)
				done[i] = true


func _rest_transform(seg: String) -> Transform3D:
	return rest_transform_for(plan, seg)


static func rest_transform_for(p_plan: BodyPlan, seg: String) -> Transform3D:
	var sh: Dictionary = p_plan.segments[seg]["shape"]
	if sh["type"] == "capsule":
		var a := BodyPlan.v3(sh["a"])
		var b := BodyPlan.v3(sh["b"])
		var y := (b - a).normalized()
		var x := y.cross(Vector3.FORWARD if absf(y.z) < 0.9 else Vector3.RIGHT).normalized()
		var z := x.cross(y).normalized()
		return Transform3D(Basis(x, y, z), (a + b) * 0.5)
	var bx := Basis(BodyPlan.v3(sh["x"]), BodyPlan.v3(sh["y"]), BodyPlan.v3(sh["z"])).orthonormalized()
	return Transform3D(bx, BodyPlan.v3(sh["centre"]))


func _joint_pos(seg: String) -> Vector3:
	var skel: Skeleton3D = visuals[0]["skeleton"]
	return _skel_rest[skel.find_bone(plan.segments[seg]["main_bone"])].origin


## Standing pose: arms hang from the A-pose, elbows slightly bent.
func _compute_target_pose() -> void:
	var extra := {
		"upperarm_l": Basis(Vector3.BACK, deg_to_rad(-38.0)),
		"upperarm_r": Basis(Vector3.BACK, deg_to_rad(38.0)),
		"forearm_l": Basis(Vector3.RIGHT, deg_to_rad(-14.0)),
		"forearm_r": Basis(Vector3.RIGHT, deg_to_rad(-14.0)),
	}
	var delta := {}  ## seg -> model-space transform taking rest to target
	for seg in plan.order:
		var parent := plan.parent_of(seg)
		var d: Transform3D = delta[parent] if parent != "" else Transform3D.IDENTITY
		if extra.has(seg):
			var pivot := d * _joint_pos(seg)
			var r := Transform3D(extra[seg], Vector3.ZERO)
			d = Transform3D(Basis.IDENTITY, pivot) * r * Transform3D(Basis.IDENTITY, -pivot) * d
		delta[seg] = d
		target_body[seg] = d * (rest_body[seg] as Transform3D)


## Per visual: which segment body drives each bone, and the bone's offset from it.
func _finish_visual(v: Dictionary) -> void:
	var segs: Dictionary = v["segs"]
	var drivers := PackedStringArray()
	var offsets: Array[Transform3D] = []
	drivers.resize(_bone_seg.size())
	offsets.resize(_bone_seg.size())
	# A visual's own root segment: the one whose parent isn't in the visual.
	var root := ""
	for s in plan.order:
		if segs.has(s) and not segs.has(plan.parent_of(s)):
			root = s
			break
	for i in _bone_seg.size():
		var seg := _bone_seg[i]
		var drv := seg
		if not segs.has(drv):
			# Walk up to an attached segment; if none (the bone is above this piece), use the piece root.
			var s := plan.parent_of(seg)
			drv = root
			while s != "":
				if segs.has(s):
					drv = s
					break
				s = plan.parent_of(s)
		drivers[i] = drv
		offsets[i] = (rest_body[drv] as Transform3D).affine_inverse() * _skel_rest[i]
	v["drivers"] = drivers
	v["offsets"] = offsets
	v["root"] = root
	# Only bones whose driver differs from their parent's need setting each
	# frame: the rest ride their parent at the rest offset (off_p^-1 * off_c
	# is the rest local pose), so the skeleton carries them (a ~3.5x cut).
	var skel: Skeleton3D = v["skeleton"]
	var roots := PackedInt32Array()
	for i in _bone_order:
		var par := skel.get_bone_parent(i)
		if par < 0 or drivers[par] != drivers[i]:
			roots.append(i)
	v["roots"] = roots
	v["primed"] = false
	_apply_visibility(v)


func _apply_visibility(v: Dictionary) -> void:
	var segs: Dictionary = v["segs"]
	if v.has("merged") and is_instance_valid(v["merged"]):
		for mi: MeshInstance3D in v["meshes"]:
			mi.visible = false
		return
	for mi: MeshInstance3D in v["meshes"]:
		var info := _mesh_info(String(mi.name))
		var seg: String = info[0]
		var kind: String = info[1]
		var other: String = info[2]
		var show := segs.has(seg) and not damage.destroyed.has(seg)
		if kind == "cap" or kind == "stub":
			show = show and not segs.has(other)
		elif kind == "shell":
			show = show and wounds.has(seg)
		mi.visible = show


## "forearm_l_cap_upperarm_l" -> ["forearm_l", "cap", "upperarm_l"].
func _mesh_info(n: String) -> Array:
	var seg := ""
	for s in plan.order:
		if n.begins_with(s + "_") and s.length() > seg.length():
			seg = s
	var rest := n.substr(seg.length() + 1)
	for kind in ["cap_", "stub_"]:
		if rest.begins_with(kind):
			return [seg, kind.trim_suffix("_"), rest.substr(kind.length())]
	if rest == "skin" or rest == "shell":
		return [seg, rest, ""]
	return [seg, "garment", rest]


func _make_body(seg: String) -> void:
	var sb := SegmentBody.new()
	sb.name = seg
	sb.setup(self, seg)
	sb.mass = plan.segment_mass(seg)
	sb.collision_layer = 2
	sb.collision_mask = 1 | 2 | 64
	# Soft tissue and joint friction: bodies settle instead of rolling forever.
	sb.angular_damp_mode = RigidBody3D.DAMP_MODE_REPLACE
	sb.angular_damp = Tuning.number("body.angular_damp", 2.5)
	sb.linear_damp_mode = RigidBody3D.DAMP_MODE_REPLACE
	sb.linear_damp = Tuning.number("body.linear_damp", 0.05)
	var pm := PhysicsMaterial.new()
	pm.friction = 0.9
	pm.bounce = 0.0
	sb.physics_material_override = pm
	var cs := CollisionShape3D.new()
	var sh: Dictionary = plan.segments[seg]["shape"]
	if sh["type"] == "capsule":
		var a := BodyPlan.v3(sh["a"])
		var b := BodyPlan.v3(sh["b"])
		var r := float(sh["radius"])
		var cap := CapsuleShape3D.new()
		cap.radius = r
		cap.height = (b - a).length() + 2.0 * r
		cs.shape = cap
		sb.shape_kind = "capsule"
		sb.cap_a = Vector3(0, -(b - a).length() * 0.5, 0)
		sb.cap_b = Vector3(0, (b - a).length() * 0.5, 0)
		sb.radius = r
		var h := cap.height
		sb.inertia_scalar = sb.mass * (h * h / 12.0 + r * r / 4.0)
	else:
		var box := BoxShape3D.new()
		box.size = Vector3(sh["size"][0], sh["size"][1], sh["size"][2])
		cs.shape = box
		sb.shape_kind = "box"
		sb.box_size = box.size
		var e := box.size
		sb.inertia_scalar = sb.mass * maxf(e.x * e.x + e.y * e.y, e.y * e.y + e.z * e.z) / 12.0
	sb.add_child(cs)
	_physics_root.add_child(sb)
	sb.global_transform = global_transform * (rest_body[seg] as Transform3D)
	bodies[seg] = sb


func _make_joint(seg: String) -> void:
	var parent := plan.parent_of(seg)
	var spec: Variant = plan.segments[seg]["joint"]
	var j := Generic6DOFJoint3D.new()
	j.name = "Joint_" + seg
	_physics_root.add_child(j)
	var pos := global_transform * _joint_pos(seg)
	var along := ((bodies[seg] as Node3D).global_position - pos).normalized()
	var basis: Basis
	var t := deg_to_rad(5.0)
	var lim := {"x": Vector2(-t, t), "y": Vector2(-t, t), "z": Vector2(-t, t)}
	if spec != null and spec["type"] == "hinge":
		# Hinge about X: elbows flex forward (+Z), knees backward (-Z).
		var flex := Vector3.BACK if seg.begins_with("forearm") else Vector3.FORWARD
		flex = global_transform.basis * flex
		var axis := along.cross(flex).normalized()
		basis = Basis(axis, along, axis.cross(along).normalized())
		lim["x"] = Vector2(-deg_to_rad(float(spec["max"])), deg_to_rad(4.0))
	else:
		var up := along
		var side := up.cross(Vector3.BACK if absf(up.z) < 0.9 else Vector3.RIGHT).normalized()
		basis = Basis(side, up, side.cross(up).normalized())
		if spec != null:
			var sw := deg_to_rad(float(spec["swing"]))
			var tw := deg_to_rad(float(spec["twist"]))
			lim = {"x": Vector2(-sw, sw), "y": Vector2(-tw, tw), "z": Vector2(-sw, sw)}
	j.global_transform = Transform3D(basis, pos)
	for ax in ["x", "y", "z"]:
		var l: Vector2 = lim[ax]
		j.call("set_flag_" + ax, Generic6DOFJoint3D.FLAG_ENABLE_ANGULAR_LIMIT, true)
		j.call("set_param_" + ax, Generic6DOFJoint3D.PARAM_ANGULAR_LOWER_LIMIT, l.x)
		j.call("set_param_" + ax, Generic6DOFJoint3D.PARAM_ANGULAR_UPPER_LIMIT, l.y)
		j.call("set_flag_" + ax, Generic6DOFJoint3D.FLAG_ENABLE_LINEAR_LIMIT, true)
		j.call("set_param_" + ax, Generic6DOFJoint3D.PARAM_LINEAR_LOWER_LIMIT, 0.0)
		j.call("set_param_" + ax, Generic6DOFJoint3D.PARAM_LINEAR_UPPER_LIMIT, 0.0)
	j.node_a = j.get_path_to(bodies[parent])
	j.node_b = j.get_path_to(bodies[seg])
	joints[seg] = j


## A body spawning where earlier loops' corpses lie passes through them for a
## moment rather than being blasted out of the overlap.
func _ignore_corpses_underfoot() -> void:
	if not is_inside_tree():
		return
	var me := global_position
	for other: Ragdoll in get_tree().get_nodes_in_group("ragdolls"):
		if other == self or other.is_alive() or other.bodies.is_empty():
			continue
		if other.segment_position("torso_lower").distance_to(me) > 1.6:
			continue
		for a: String in bodies:
			for b: String in other.bodies:
				(bodies[a] as RigidBody3D).add_collision_exception_with(other.bodies[b])
				_spawn_exceptions.append([bodies[a], other.bodies[b]])
	_spawn_exception_t = Tuning.number("body.spawn_pass_through_s", 1.0)


func _drop_spawn_exceptions(delta: float) -> void:
	_spawn_exception_t -= delta
	if _spawn_exception_t > 0.0:
		return
	for pair: Array in _spawn_exceptions:
		if is_instance_valid(pair[0]) and is_instance_valid(pair[1]):
			(pair[0] as RigidBody3D).remove_collision_exception_with(pair[1])
	_spawn_exceptions.clear()


func _collision_exceptions() -> void:
	var pairs := [["thigh_l", "thigh_r"], ["upperarm_l", "head"], ["upperarm_r", "head"],
		["upperarm_l", "torso_lower"], ["upperarm_r", "torso_lower"], ["thigh_l", "torso_upper"], ["thigh_r", "torso_upper"]]
	for p in pairs:
		if bodies.has(p[0]) and bodies.has(p[1]):
			(bodies[p[0]] as RigidBody3D).add_collision_exception_with(bodies[p[1]])


# --- Simulation ------------------------------------------------------------

## Fully limp for `seconds` (thrown, grabbed): no standing pose fighting the
## motion, no pull back to `home`. Afterwards the get-up logic takes over
## from wherever the body ended up.
## Impacts in the next `seconds` hit `k` times harder (thrown by a super).
func boost_impacts(k: float, seconds: float) -> void:
	impact_boost = k
	_boost_t = seconds


func knock_out(seconds: float) -> void:
	_knocked_out = maxf(_knocked_out, seconds)
	strength = 0.0
	for s: String in seg_strength:
		seg_strength[s] = 0.0


func is_alive() -> bool:
	return damage.alive


func _physics_process(delta: float) -> void:
	var _pt := Prof.t0()
	_prof_physics_process(delta)
	Prof.add("ragdoll.physics", _pt)


## Is this a tick on which this body is posed and driven (animation LOD)?
func lod_due() -> bool:
	return lod_every <= 1 or (Engine.get_physics_frames() + _lod_phase) % lod_every == 0


func _limb_lost(prefixes: Array) -> bool:
	for side in ["_l", "_r"]:
		for part: String in prefixes:
			var seg: String = part + side
			if damage.severed.has(seg) or damage.destroyed.has(seg):
				return true
	return false


func _check_cripple() -> void:
	if dying or not damage.alive:
		return
	var legs := _limb_lost(["thigh", "shin"]) or damage.broken.has("thigh_l") or damage.broken.has("thigh_r") \
			or (damage.broken.has("shin_l") and damage.broken.has("shin_r"))
	var arms := _limb_lost(["upperarm", "forearm"])
	var heavy := damage.total > damage.lethal() * Tuning.number("body.cripple_k", 0.4)
	if legs or arms or heavy:
		become_dying()


## Down for good: limp, writhing, crawling, bleeding out (8-30 s).
func become_dying() -> void:
	if dying or not damage.alive:
		return
	dying = true
	go_physical()
	wake()
	strength = 0.0
	pose_params = {}
	var rng := RandomNumberGenerator.new()
	rng.seed = get_instance_id()
	_bleed_life = rng.randf_range(Tuning.number("body.bleed_min_s", 8.0), Tuning.number("body.bleed_max_s", 30.0))
	crippled.emit()


func _dying_step(delta: float) -> void:
	_bleed_life -= delta
	if _bleed_life <= 0.0:
		damage.kill()
		_on_death()
		return
	strength = 0.0
	# Vigor fades as they bleed out: big thrashing at first, twitches at the end.
	var vigor := clampf(_bleed_life / 12.0, 0.15, 1.0)
	_writhe_t -= delta
	if _writhe_t <= 0.0:
		_writhe_t = FxRng.randf_range(0.18, 0.55) / vigor
		var limbs: Array[String] = []
		for seg in ["upperarm_l", "forearm_l", "upperarm_r", "forearm_r", "thigh_l", "shin_l", "thigh_r", "shin_r", "head"]:
			if bodies.has(seg) and not damage.destroyed.has(seg) and (visuals[0]["segs"] as Dictionary).has(seg):
				limbs.append(seg)
		if not limbs.is_empty():
			var b := bodies[limbs[int(FxRng.randf() * limbs.size()) % limbs.size()]] as RigidBody3D
			var kick := Vector3(FxRng.randf_range(-1, 1), FxRng.randf_range(-0.5, 1), FxRng.randf_range(-1, 1)).normalized()
			b.angular_velocity += kick * Tuning.number("body.writhe_spin", 6.0) * vigor
			b.linear_velocity += Vector3(FxRng.randf_range(-1, 1), FxRng.randf_range(0.2, 1.0), FxRng.randf_range(-1, 1)) * 0.8 * vigor
	# Crawl: an arm that's still attached reaches and drags the body away.
	_crawl_t -= delta
	if _crawl_t <= 0.0 and bodies.has("torso_upper") and not damage.destroyed.has("torso_upper"):
		_crawl_t = FxRng.randf_range(0.9, 1.6)
		var arm := ""
		for side in ["_r", "_l"]:
			var ok := true
			for part in ["upperarm", "forearm"]:
				if damage.severed.has(part + side) or damage.destroyed.has(part + side):
					ok = false
			if ok:
				arm = "forearm" + side
				break
		if arm != "" and bodies.has(arm) and vigor > 0.25:
			var chest := bodies["torso_upper"] as RigidBody3D
			var away := Vector3(FxRng.randf_range(-1, 1), 0, FxRng.randf_range(-1, 1))
			if crawl_from != Vector3.INF:
				away = chest.global_position - crawl_from
			away.y = 0.0
			away = away.normalized() if away.length() > 0.01 else Vector3.FORWARD
			(bodies[arm] as RigidBody3D).linear_velocity += (away + Vector3.UP * 0.6) * 2.5 * vigor
			chest.linear_velocity += (away * 0.9 + Vector3.UP * 0.15) * Tuning.number("body.crawl_speed", 0.9) * vigor


func _judge_lod() -> void:
	_lod_judge -= 1
	if _lod_judge > 0:
		return
	_lod_judge = 20
	_lod_phase = get_instance_id() % 8
	var cam := get_viewport().get_camera_3d() if is_inside_tree() else null
	if cam == null or not damage.alive or not kinematic:
		lod_every = 1
		return
	var to := home.origin - cam.global_position
	var d := to.length()
	var near := Tuning.number("lod.anim_near_m", 22.0)
	var mid := Tuning.number("lod.anim_mid_m", 55.0)
	var n := 1 if d < near else (2 if d < mid else 4)
	if d > 8.0 and (-cam.global_basis.z).dot(to / maxf(d, 0.01)) < 0.2:
		n *= 2  # out of view
	lod_every = mini(n, 8)


func _prof_physics_process(delta: float) -> void:
	_judge_lod()
	if lod_every > 1 and kinematic and damage.alive and _pending_impulses.is_empty():
		if not lod_due():
			_lod_dt += delta
			return
		delta += _lod_dt
		_lod_dt = 0.0
	if not _spawn_exceptions.is_empty():
		_drop_spawn_exceptions(delta)
	if not _pending_impulses.is_empty():
		for pi in _pending_impulses:
			(pi[0] as RigidBody3D).apply_impulse(pi[1], pi[2])
		_pending_impulses.clear()
	if _boost_t > 0.0:
		_boost_t -= delta
	if not damage.alive:
		_dying = maxf(0.0, _dying - delta)
		if condition.x < 0.85:
			_pale_t += delta
			if _pale_t >= 0.5:
				_pale_t = 0.0
				var k := Tuning.number("body.pale_s", 25.0)
				set_condition(Vector4(minf(0.85, condition.x + 0.5 * 0.85 / maxf(k, 1.0)), 0, 0, 0))
		# Checked every 3rd tick (staggered per body), with the time it covers.
		_settle_acc += delta
		if (Engine.get_physics_frames() + get_instance_id()) % 3 == 0:
			_settle(_settle_acc)
			_settle_acc = 0.0
	if damage.alive and dying:
		_dying_step(delta)
		return
	if damage.alive:
		_cripple_check -= 1
		if _cripple_check <= 0:
			_cripple_check = 6
			_check_cripple()
	# Recover from staggers while alive (not while knocked out); the badly hurt bleed out.
	if damage.alive:
		if _knocked_out > 0.0:
			_knocked_out -= delta
			strength = 0.0
		else:
			strength = minf(1.0, strength + delta * Tuning.number("body.recover_rate", 1.2))
		if not damage.severed.is_empty() or damage.total > damage.lethal() * 0.5:
			damage.total += Tuning.number("body.bleed_out_j_per_s", 90.0) * delta
			if damage.total >= damage.lethal():
				damage.kill()
				_on_death()
	var global_k := strength if damage.alive else 0.5 * (_dying / 0.6)
	if global_k <= 0.001:
		return
	var main_segs: Dictionary = visuals[0]["segs"]
	var support := _support() if damage.alive else 0.0
	var kp := Tuning.number("body.pose_kp", 500.0)
	var kd := Tuning.number("body.pose_kd", 40.0)
	var max_t := Tuning.number("body.pose_max_torque", 260.0)
	var frame := Transform3D(home.basis, Vector3.ZERO)
	if damage.alive and not pose_params.is_empty():
		var posed := poser.pose(pose_params)
		for s2 in plan.order:
			target_body[s2] = (posed[s2] as Transform3D) * (rest_body[s2] as Transform3D)
	if damage.alive and not dying and pose_params.has("anim") and Tuning.number("body.kinematic", 1.0) > 0.5:
		if kinematic:
			_drive_kinematic(delta)
			return
		_phys_t += delta
		if _can_rejoin():
			go_kinematic()
		elif _stuck_upright():
			# Knocked further than the rejoin reach but still on its feet (a
			# heavy body shoved by a blow): stand where it is, not stooped
			# forever between "down" and "home".
			var pelvis0: SegmentBody = bodies[ROOT_SEG]
			home = Transform3D(home.basis, Vector3(pelvis0.global_position.x, home.origin.y, pelvis0.global_position.z))
			go_kinematic(Tuning.number("body.get_up_blend_s", 0.5) * 0.6)
		elif _stuck_anywhere():
			# Neither lying flat nor standing: perched on a car roof, slumped
			# against a wall, its anchor moved away. After a long still spell
			# it stands up on whatever is under it.
			var pel: SegmentBody = bodies[ROOT_SEG]
			var q := PhysicsRayQueryParameters3D.create(pel.global_position, pel.global_position + Vector3.DOWN * 4.0, 1)
			var own: Array[RID] = []
			for b: RigidBody3D in bodies.values():
				own.append(b.get_rid())
			q.exclude = own
			var hit := get_world_3d().direct_space_state.intersect_ray(q)
			var floor_y: float = (hit["position"] as Vector3).y if not hit.is_empty() else home.origin.y
			home = Transform3D(home.basis, Vector3(pel.global_position.x, floor_y, pel.global_position.z))
			wants_get_up.emit()
			go_kinematic(Tuning.number("body.get_up_blend_s", 0.5))
		else:
			_check_down(delta)
	for seg in plan.order:
		if not main_segs.has(seg):
			continue
		var k := global_k * float(seg_strength[seg])
		if k <= 0.001:
			continue
		var sb: SegmentBody = bodies[seg]
		var want := frame.basis * (target_body[seg] as Transform3D).basis
		var err := (want * sb.global_transform.basis.inverse()).orthonormalized().get_rotation_quaternion()
		if err.w < 0.0:
			err = -err
		var angle := 2.0 * acos(clampf(err.w, -1.0, 1.0))
		var axis := Vector3(err.x, err.y, err.z)
		axis = axis.normalized() if axis.length() > 1e-6 else Vector3.ZERO
		# Desired angular acceleration, turned into torque through the body's real
		# inertia tensor so low-inertia axes (a limb's twist) aren't over-driven.
		var alpha := (axis * angle * kp - sb.angular_velocity * kd) * k
		var st := PhysicsServer3D.body_get_direct_state(sb.get_rid())
		var inv_i: Basis = st.inverse_inertia_tensor if st else Basis.IDENTITY
		var tq := inv_i.inverse() * alpha if absf(inv_i.determinant()) > 1e-12 else alpha * sb.inertia_scalar
		sb.apply_torque(tq.limit_length(max_t * k * sb.mass / 10.0))
	if support > 0.001:
		var pelvis: SegmentBody = bodies[ROOT_SEG]
		var want_pos := home * (rest_body[ROOT_SEG] as Transform3D).origin
		var err_p := want_pos - pelvis.global_position
		err_p.x *= follow
		err_p.z *= follow
		var m := _attached_mass()
		var f := (err_p * Tuning.number("body.support_kp", 120.0) - pelvis.linear_velocity * Tuning.number("body.support_kd", 18.0)) * m
		f.y += m * 9.81
		pelvis.apply_central_force(f * support)


## Corpses: once calm for a moment, damp harder; once calm for longer, freeze.
func _settle(delta: float) -> void:
	if frozen or hooked:
		return
	# Calm when at most one segment is still moving: one buzzing limb against a
	# contact must not keep a whole corpse awake (the damping below settles it).
	var moving := 0
	var flying := false
	for seg: String in bodies:
		if damage.destroyed.has(seg):
			continue
		var b: RigidBody3D = bodies[seg]
		var lv := b.linear_velocity.length()
		if lv > 0.35 or b.angular_velocity.length() > 2.5:
			moving += 1
		# A torn-off part still travelling is not "one buzzing limb": freezing
		# now would leave it hanging in the air.
		if lv > 1.0:
			flying = true
	var calm := moving <= 1 and not flying and _pieces_grounded()
	_calm = _calm + delta if calm else 0.0
	_dead_time += delta
	# Fallback: a corpse long dead that is no longer travelling is settled, whatever its limbs do.
	if _dead_time > Tuning.number("body.settle_force_after", 6.0):
		var travelling := false
		for seg: String in bodies:
			if (bodies[seg] as RigidBody3D).linear_velocity.length() > 0.5:
				travelling = true
				break
		if not travelling and _pieces_grounded():
			_calm = maxf(_calm, Tuning.number("body.settle_freeze_after", 2.5) + 0.01)
	var damp_after := Tuning.number("body.settle_damp_after", 1.0)
	if _calm > damp_after:
		for seg: String in bodies:
			(bodies[seg] as RigidBody3D).angular_damp = 10.0
			(bodies[seg] as RigidBody3D).linear_damp = 2.0
	if _calm > Tuning.number("body.settle_freeze_after", 2.5):
		frozen = true
		for seg: String in bodies:
			var b: RigidBody3D = bodies[seg]
			b.freeze_mode = _corpse_freeze_mode()
			b.freeze = true


## Every separate piece of this body (the trunk and each torn-off part) is
## touching something: nothing is in mid-air, so freezing leaves nothing
## hanging.
func _pieces_grounded() -> bool:
	for v in visuals:
		var touching := false
		for seg: String in v["segs"]:
			if damage.destroyed.has(seg) or not bodies.has(seg):
				continue
			if (bodies[seg] as RigidBody3D).get_contact_count() > 0:
				touching = true
				break
		if not touching and not (v["segs"] as Dictionary).is_empty():
			var any_alive := false
			for seg: String in v["segs"]:
				if not damage.destroyed.has(seg):
					any_alive = true
			if any_alive:
				return false
	return true


# --- Saving and restoring a corpse (CorpseKeeper bakes far ones) -----------

## Everything needed to rebuild this corpse exactly as it lies.
func capture() -> Dictionary:
	var xf := {}
	for seg: String in bodies:
		xf[seg] = (bodies[seg] as Node3D).global_transform
	return {"variant": variant, "look_seed": look_seed, "role": get_meta("role", ""), "look": look_override, "xform": global_transform, "bodies": xf,
		"severed": damage.severed.keys(), "destroyed": damage.destroyed.keys(),
		"broken": damage.broken.keys(), "wounds": wounds.duplicate(true), "taken": damage.taken.duplicate(),
		"vox": flesh.capture() if flesh else {}}


## A corpse rebuilt from capture(): same pose, missing parts, wounds and look,
## frozen where it lay and fully hittable again. No blood, no hit pause.
static func restore(parent: Node, state: Dictionary) -> Ragdoll:
	var r := Ragdoll.new()
	r.variant = state["variant"]
	r.look_seed = int(state["look_seed"])
	if str(state.get("role", "")) != "":
		r.set_meta("role", state["role"])
	r.look_override = state.get("look", {})
	r.name = "Ragdoll_%s" % r.variant
	parent.add_child(r)
	r.global_transform = state["xform"]
	r.build(false)
	r.damage.alive = false
	r.kinematic = false
	for seg: String in r.plan.order:
		if seg in state["destroyed"]:
			r._destroy_quietly(seg)
	for seg: String in r.plan.order:
		if seg in state["severed"] and r.joints.has(seg):
			r.sever(seg)
	for seg: String in state["broken"]:
		r.damage.broken[seg] = true
	r.damage.taken.merge(state["taken"], true)
	r.wounds = (state["wounds"] as Dictionary).duplicate(true)
	if not r.wounds.is_empty():
		r.unmerge()
	var xf: Dictionary = state["bodies"]
	for seg: String in xf:
		if r.bodies.has(seg):
			var b := r.bodies[seg] as RigidBody3D
			b.global_transform = xf[seg]
			b.linear_velocity = Vector3.ZERO
			b.angular_velocity = Vector3.ZERO
			b.reset_physics_interpolation()
	if r.flesh and not (state.get("vox", {}) as Dictionary).is_empty():
		r.flesh.restore(state["vox"])
	r.settle_now()
	r._wounds_dirty = true
	for v in r.visuals:
		r._apply_visibility(v)
		r._drive(v)
		r._update_wounds(v)
	r.register_systems()
	return r


## A burst segment without the burst: gone, no collision, no signals.
func _destroy_quietly(seg: String) -> void:
	damage.destroyed[seg] = true
	if joints.has(seg):
		sever(seg)
	for c in plan.order:
		if plan.parent_of(c) == seg and joints.has(c):
			sever(c)
	var b := bodies[seg] as RigidBody3D
	b.collision_layer = 0
	b.collision_mask = 0
	b.freeze = true
	if flesh and flesh.mis.has(seg):
		(flesh.mis[seg] as Node3D).visible = false


## Freeze a corpse where it lies right now (a rewind does this to every corpse:
## the dead are part of the room's record, and the living must not shove them).
## A settled corpse is static scenery to the physics engine (cheap: Jolt's
## static layer), not kinematic (which kept 30 corpses costing ~7 ms a step).
static func _corpse_freeze_mode() -> RigidBody3D.FreezeMode:
	return RigidBody3D.FREEZE_MODE_STATIC if Tuning.number("lod.corpse_static", 1.0) > 0.5 else RigidBody3D.FREEZE_MODE_KINEMATIC


func settle_now() -> void:
	if damage.alive or frozen or hooked:
		return
	_calm = Tuning.number("body.settle_freeze_after", 2.5) + 1.0
	frozen = true
	for seg: String in bodies:
		var b: RigidBody3D = bodies[seg]
		b.freeze_mode = _corpse_freeze_mode()
		b.freeze = true


## Hits and cuts wake a settled corpse.
## A settled corpse near you draws as ONE static mesh (CorpseKeeper.posed_mesh)
## instead of ~40 skinned pieces and their shadows; physics, collision and
## wounds stay as they are. Anything that wakes it swaps the real pieces back.
var still_view: MeshInstance3D


## Every wound on the body (all segments) in the space of `space` (world
## transform), for one material shared across segments: [positions, dirs,
## count], the largest MAX_WOUNDS kept.
func wound_arrays(space: Transform3D) -> Array:
	var all: Array = []
	var inv := space.affine_inverse()
	for seg: String in wounds:
		if not bodies.has(seg):
			continue
		var w := inv * (bodies[seg] as Node3D).global_transform
		for wd: Dictionary in wounds[seg]:
			var p: Vector3 = w * (wd["p"] as Vector3)
			var d: Vector3 = w.basis * (wd["d"] as Vector3)
			all.append([Vector4(p.x, p.y, p.z, float(wd["r"])), Vector4(d.x, d.y, d.z, float(wd["k"]))])
	all.sort_custom(func(a: Array, b: Array) -> bool: return (a[0] as Vector4).w > (b[0] as Vector4).w)
	var pos := PackedVector4Array()
	var dirs := PackedVector4Array()
	for i in mini(all.size(), MAX_WOUNDS):
		pos.append(all[i][0])
		dirs.append(all[i][1])
	var n := pos.size()
	pos.resize(MAX_WOUNDS)
	dirs.resize(MAX_WOUNDS)
	return [pos, dirs, n]


func make_still() -> bool:
	if still_view or not frozen or is_alive() or flesh:
		return false  # voxel people: frozen block meshes are already cheap
	# In the skeleton's space: the wound shader places wounds in model space.
	var space: Transform3D = (visuals[0]["skeleton"] as Node3D).global_transform
	var mi := CorpseKeeper.posed_mesh(self, space, false)
	if mi == null:
		return false
	still_view = mi
	mi.name = "Still"
	add_child(mi)
	mi.top_level = true
	mi.global_transform = space
	for v in visuals:
		(v["node"] as Node3D).visible = false
		if v.has("merged") and is_instance_valid(v["merged"]):
			(v["merged"] as Node3D).visible = false
	return true


func drop_still() -> void:
	if still_view == null:
		return
	still_view.queue_free()
	still_view = null
	for v in visuals:
		(v["node"] as Node3D).visible = true
		if v.has("merged") and is_instance_valid(v["merged"]):
			(v["merged"] as Node3D).visible = true
		_apply_visibility(v)


func wake() -> void:
	_calm = 0.0
	_dead_time = 0.0
	drop_still()
	if not frozen:
		return
	frozen = false
	for seg: String in bodies:
		var b: RigidBody3D = bodies[seg]
		if damage.destroyed.has(seg):
			continue  # burst: stays inert and invisible
		b.freeze = false
		b.angular_damp = Tuning.number("body.angular_damp", 2.5)
		b.linear_damp = Tuning.number("body.linear_damp", 0.05)


func _attached_mass() -> float:
	var m := 0.0
	for seg: String in visuals[0]["segs"]:
		m += plan.segment_mass(seg)
	return m


## How well the legs hold the body up: 1 with two good legs, less when broken or gone.
func _support() -> float:
	var s := strength
	for side in ["_l", "_r"]:
		var leg := 1.0
		for part in ["thigh", "shin", "foot"]:
			var seg: String = part + side
			if damage.severed.has(seg) or not (visuals[0]["segs"] as Dictionary).has(seg):
				leg = 0.0
			elif damage.broken.has(seg):
				leg = minf(leg, 0.15)
		s *= 0.5 + 0.5 * leg if leg > 0.0 else 0.2
	return s


# --- Damage ----------------------------------------------------------------

## A projectile or blade put `energy` joules into `seg`. `momentum` is the
## push (N s, world) to apply at `point`.
func take_hit(seg: String, energy: float, hits_bone: bool, point: Vector3, dir: Vector3, momentum: Vector3) -> void:
	if not bodies.has(seg):
		return
	# Armoured (meta "armour" < 1: a rival super while it has health left):
	# the blow is reported in full (`armoured_hit`, its owner's health pool)
	# and the body itself is not injured; a big blow staggers it (a share of
	# the momentum, a moment knocked loose).
	var armour := float(get_meta("armour", 1.0))
	if armour < 1.0:
		armoured_hit.emit(seg, energy, point)
		hit_taken.emit(seg, energy * armour, point, dir)
		if energy * armour >= 400.0:
			var was := frozen or kinematic
			go_physical()
			wake()
			knock_out(0.4)
			var sb0: SegmentBody = bodies[seg]
			if was:
				_pending_impulses.append([sb0, momentum * armour * 3.0, point - sb0.global_position])
			else:
				sb0.apply_impulse(momentum * armour * 3.0, point - sb0.global_position)
		return
	var was_frozen := frozen or kinematic
	go_physical()
	wake()
	var sb: SegmentBody = bodies[seg]
	if was_frozen:
		_pending_impulses.append([sb, momentum, point - sb.global_position])
	else:
		sb.apply_impulse(momentum, point - sb.global_position)
	hit_taken.emit(seg, energy, point, dir)
	# Stagger: knock strength out, more in the segment that was hit.
	strength = maxf(0.15, strength - energy / Tuning.number("body.stagger_j", 500.0))
	seg_strength[seg] = minf(float(seg_strength[seg]), 0.2)
	_last_hit = [point, dir, energy]
	_handle(damage.apply(seg, energy, hits_bone))


## Destroy `seg` outright: everything attached below it flies off as its own
## piece, it vanishes (no collision), and the neighbours show torn stumps.
## The blood, mist and gibs come from the systems listening to `burst`.
func burst_segment(seg: String, point: Vector3, dir: Vector3, energy: float) -> void:
	if not bodies.has(seg):
		return
	unmerge()
	wake()
	go_physical()
	damage.destroyed[seg] = true
	var at := segment_position(seg)
	if plan.parent_of(seg) != "" and joints.has(seg):
		sever(seg)
	for c in plan.order:
		if plan.parent_of(c) == seg and joints.has(c):
			sever(c)
	var b := bodies[seg] as RigidBody3D
	b.collision_layer = 0
	b.collision_mask = 0
	b.freeze = true
	# The blast throws what's left: nearby parts get a kick away from the
	# burst and along the blow, falling off with distance. (Deferred: a body
	# unfrozen this tick drops impulses given in the same tick.)
	var push := sqrt(maxf(energy, 0.0)) * Tuning.number("gore.burst_push", 0.12)
	for s: String in bodies:
		if s == seg or damage.destroyed.has(s):
			continue
		var sb := bodies[s] as RigidBody3D
		var off := sb.global_position - at
		var fall := clampf(1.0 - off.length() / 1.2, 0.0, 1.0)
		if fall <= 0.0:
			continue
		var v := (off.normalized() + dir * 0.8 + Vector3.UP * 0.3) * push * fall
		_pending_impulses.append([sb, v * sb.mass, Vector3.ZERO])
	for v in visuals:
		_apply_visibility(v)
	# Torn flesh on what it was joined to.
	var r := 0.06 + 0.05 * sqrt(plan.segment_mass(seg))
	for n in plan.order:
		if n != seg and (plan.parent_of(n) == seg or plan.parent_of(seg) == n):
			add_wound(n, global_transform * _joint_pos(n if plan.parent_of(n) == seg else seg), Vector3.ZERO, r, TEAR)
	if flesh:
		flesh.burst(seg, dir, energy)
	if seg == "head" or seg.begins_with("torso"):
		kill()
	burst.emit(seg, at if point == Vector3.ZERO else point, dir, energy)
	Sfx.at(self, "burst", at)


## Mark a wound on `seg` at world `point`, travelling along world `dir`.
func add_wound(seg: String, point: Vector3, dir: Vector3, radius: float, kind: int, energy := 0.0) -> void:
	if not bodies.has(seg):
		return
	unmerge()
	if flesh and GameSettings.gore != GameSettings.GORE_OFF:
		flesh.carve(seg, point, dir, radius)
	var inv := (bodies[seg] as Node3D).global_transform.affine_inverse()
	if not wounds.has(seg):
		wounds[seg] = []
	var list: Array = wounds[seg]
	list.append({"p": inv * point, "d": (inv.basis * dir).normalized() if dir != Vector3.ZERO else Vector3.ZERO, "r": radius, "k": kind})
	if list.size() > MAX_WOUNDS:
		list.pop_front()
	for v in visuals:
		if (v["segs"] as Dictionary).has(seg):
			_apply_visibility(v)
	_wounds_dirty = true
	wounded.emit(seg, point, dir, energy, kind)


func on_blunt(seg: String, energy: float, point: Vector3, normal := Vector3.ZERO, speed := 0.0) -> void:
	if energy < 1.0 or not bodies.has(seg) or frozen or damage.destroyed.has(seg):
		return
	if _boost_t > 0.0:
		energy *= impact_boost
	if float(get_meta("armour", 1.0)) < 1.0:
		# Armoured: slammed into something, the pool takes it, not the body.
		if energy > 300.0:
			armoured_hit.emit(seg, energy, point)
		impacted.emit(seg, energy, point, normal, speed)
		return
	impacted.emit(seg, energy, point, normal, speed)
	if energy >= Tuning.number("gore.impact_wound_j", 400.0):
		add_wound(seg, point, -normal, clampf(0.04 + energy / 40000.0, 0.04, 0.14), BLUNT, energy)
	hit_taken.emit(seg, energy, point, Vector3.ZERO)
	_last_hit = [point, -normal, energy]
	_handle(damage.apply(seg, energy, false))


func kill() -> void:
	if damage.alive:
		damage.kill()
		_on_death()


func _handle(events: Array[Dictionary]) -> void:
	for e in events:
		match e["type"]:
			"break":
				var seg: String = e["segment"]
				for s in plan.subtree(seg):
					seg_strength[s] = 0.0
				bone_broken.emit(seg)
				Sfx.at(self, "bone_break", segment_position(seg))
			"sever":
				sever(e["segment"])
			"burst":
				burst_segment(e["segment"], _last_hit[0], _last_hit[1], _last_hit[2])
			"death":
				_on_death()


## Leave the animation: segments become dynamic, keeping their motion.
func go_physical() -> void:
	if not kinematic:
		return
	kinematic = false
	_phys_t = 0.0
	for seg: String in bodies:
		var b: RigidBody3D = bodies[seg]
		if not (visuals[0]["segs"] as Dictionary).has(seg):
			continue
		b.freeze = false
		# The pose's own speed, but no more than a person moves: a pose that
		# jumped (animation LOD, a shove, a teleport) reads as 20-30 m/s and
		# the body went limp into the ground at that.
		b.linear_velocity = (_kin_vel.get(seg, Vector3.ZERO) as Vector3).limit_length(Tuning.number("body.handoff_cap_mps", 7.0))
		b.angular_velocity = Vector3.ZERO


## Back onto the animation (blending from where the body is over a moment).
func go_kinematic(blend_s := -1.0) -> void:
	if kinematic or not damage.alive or frozen or hooked:
		return
	kinematic = true
	_kin_blend = 0.0
	_kin_blend_s = blend_s if blend_s > 0.0 else Tuning.number("body.kin_blend_s", 0.3)
	for seg: String in bodies:
		if not (visuals[0]["segs"] as Dictionary).has(seg):
			continue
		var b: RigidBody3D = bodies[seg]
		b.freeze_mode = RigidBody3D.FREEZE_MODE_KINEMATIC
		b.freeze = true


var _kin_blend_s := 0.3


func _drive_kinematic(delta: float) -> void:
	_kin_blend = minf(1.0, _kin_blend + delta / maxf(_kin_blend_s, 0.01))
	var main_segs: Dictionary = visuals[0]["segs"]
	for seg in plan.order:
		if not main_segs.has(seg):
			continue
		var sb: SegmentBody = bodies[seg]
		var want: Transform3D = home * (target_body[seg] as Transform3D)
		var cur := sb.global_transform
		var nx := want if _kin_blend >= 1.0 else cur.interpolate_with(want, clampf(_kin_blend * 1.5, 0.0, 1.0))
		_kin_vel[seg] = (nx.origin - cur.origin) / maxf(delta, 1e-4)
		sb.global_transform = nx
	_vis_dirty = true


## A staggered body may rejoin the animation once it is upright, steady and
## standing where it should be.
## Loose a while, recovered, on its legs, just not near home or not upright.
func _stuck_upright() -> bool:
	if _phys_t < Tuning.number("body.rejoin_after_s", 1.0) or strength < 0.8 or _support() < 0.8:
		return false
	# The pelvis at standing height and settled is enough: a heavy torso can
	# hang folded over its legs (the motors can't lift it), and blending back
	# to the animation straightens it.
	var pelvis: SegmentBody = bodies[ROOT_SEG]
	var stand_y := (rest_body[ROOT_SEG] as Transform3D).origin.y
	return pelvis.global_position.y - home.origin.y > stand_y * 0.7 and pelvis.linear_velocity.length() < 1.5


func _stuck_anywhere() -> bool:
	if _phys_t < Tuning.number("body.stuck_s", 4.0) or strength < 0.5 or _knocked_out > 0.0 or _limb_lost(["thigh", "shin"]):
		return false
	var pelvis: SegmentBody = bodies[ROOT_SEG]
	return pelvis.linear_velocity.length() < 0.5 and _down_t >= 0.0


func _can_rejoin() -> bool:
	if _phys_t < Tuning.number("body.stagger_min_s", 0.45) or strength < 0.9:
		return false
	if not pose_params.has("anim") or _support() < 0.95:
		return false
	var pelvis: SegmentBody = bodies[ROOT_SEG]
	var want := home * (rest_body[ROOT_SEG] as Transform3D).origin
	# Upright and near where it should stand (a walking body is moving, so no speed test).
	var up := (bodies["torso_upper"] as Node3D).global_position - pelvis.global_position
	return absf(pelvis.global_position.y - want.y) < 0.2 and up.normalized().y > 0.5 and Vector2(pelvis.global_position.x - want.x, pelvis.global_position.z - want.z).length() < 0.7


## Knocked flat but alive with legs to stand on: ask to get up after a beat.
func _check_down(delta: float) -> void:
	var pelvis: SegmentBody = bodies[ROOT_SEG]
	var stand_y := (rest_body[ROOT_SEG] as Transform3D).origin.y
	if pelvis.global_position.y - home.origin.y < stand_y * 0.5 and pelvis.linear_velocity.length() < 0.8:
		_down_t += delta
	else:
		_down_t = 0.0
	if _down_t > Tuning.number("body.get_up_after_s", 1.0) and strength > 0.5 and _support() > 0.5 and pose_params.has("anim"):
		_down_t = -3.0
		# Stand up where the body lies, facing the way its chest points.
		var chest := (bodies["torso_upper"] as Node3D).global_position - pelvis.global_position
		var yaw := atan2(chest.x, chest.z)
		home = Transform3D(Basis(Vector3.UP, yaw), Vector3(pelvis.global_position.x, home.origin.y, pelvis.global_position.z))
		wants_get_up.emit()
		go_kinematic(Tuning.number("body.get_up_blend_s", 0.5))


func _on_death() -> void:
	go_physical()
	_dying = 0.6
	if GameSettings.gore == GameSettings.GORE_OFF:
		# The dead unwind into clockwork: brass-tinted, no blood.
		for v in visuals:
			for m: ShaderMaterial in (v["wound_mats"] as Dictionary).values():
				m.set_shader_parameter("tint", Color(0.85, 0.66, 0.36))
	died.emit()
	# Tallymen (and every body with gore Off) die with brass and gears inside.
	if variant == "tallyman" or variant == "foreman" or GameSettings.gore == GameSettings.GORE_OFF:
		Sfx.at(self, "brass_rattle", segment_position("torso_upper"))
	if is_inside_tree():
		# A bound method, not a lambda capturing self: the body may be freed
		# first (frozen into a statue, taken by the beam), and a freed
		# lambda capture errors; a freed object's connections just drop.
		get_tree().create_timer(0.45, false).timeout.connect(_fall_sound)


func _fall_sound() -> void:
	if not bodies.is_empty():
		Sfx.at(self, "body_fall", segment_position("torso_lower"))


## Cut `seg` (and everything below it) from its parent.
func sever(seg: String) -> Node3D:
	if not joints.has(seg):
		return null
	unmerge()
	wake()
	var j: Joint3D = joints[seg]
	joints.erase(seg)
	j.queue_free()
	# Find the visual that currently holds this segment and split it. The new
	# piece takes only the segments still attached there: limbs already torn
	# off below this cut live in their own piece. (Taking the whole subtree
	# drew a second copy of them, stretched between the two pieces.)
	var sub := PackedStringArray()
	for v in visuals:
		var segs: Dictionary = v["segs"]
		if segs.has(seg):
			for s in plan.subtree(seg):
				if segs.has(s):
					sub.append(s)
					segs.erase(s)
			_finish_visual(v)
			break
	if sub.is_empty():
		sub.append(seg)
	var piece := _add_visual(sub)
	_finish_visual(piece)
	for s in sub:
		seg_strength[s] = 0.0
		damage.severed[s] = true
	if seg == "head" or sub.has("head"):
		kill()
	var jp := global_transform * _joint_pos(seg)
	var parent := plan.parent_of(seg)
	var r := 0.05 + 0.4 * float(plan.segments[seg]["bone_radius"]) * 10.0 * 0.1
	add_wound(seg, jp, Vector3.ZERO, r, TEAR)
	add_wound(parent, jp, Vector3.ZERO, r, TEAR)
	severed.emit(seg, piece["node"])
	Sfx.at(self, "sever", jp)
	return piece["node"]


# --- Presentation ----------------------------------------------------------

func _process(_delta: float) -> void:
	var _pt := Prof.t0()
	_prof_process(_delta)
	Prof.add("ragdoll.visual", _pt)


func _prof_process(_delta: float) -> void:
	if flesh:
		flesh.step()
		return
	var moving := not frozen or _wounds_dirty
	# Animation LOD: a far body's skeleton follows only when its pose changed.
	if moving and lod_every > 1 and kinematic and not _wounds_dirty and not _vis_dirty:
		return
	# Visual LOD for loose bodies (falling, flung, settling): near ones every
	# frame, far or unseen ones every few (skeleton + wound uploads are the
	# bulk of a body's per-frame cost in a massacre).
	if moving and not kinematic and not _wounds_dirty and not _vis_dirty:
		var every := _visual_every()
		if every > 1 and (Engine.get_process_frames() + _lod_phase) % every != 0:
			return
	_vis_dirty = false
	for v in visuals:
		if moving:
			var t0 := Prof.t0()
			_drive(v)
			Prof.add("ragdoll.vis.drive", t0)
			var t1 := Prof.t0()
			_update_wounds(v)
			Prof.add("ragdoll.vis.wounds", t1)
	_wounds_dirty = false


func _visual_every() -> int:
	var cam := get_viewport().get_camera_3d()
	if cam == null or not bodies.has(ROOT_SEG):
		return 1
	var to := (bodies[ROOT_SEG] as Node3D).global_position - cam.global_position
	if to.dot(-cam.global_basis.z) < -2.0:
		return 6  # behind you
	var d := to.length()
	if d > Tuning.number("lod.visual_far_m", 45.0):
		return 4
	if d > Tuning.number("lod.visual_mid_m", 18.0):
		return 2
	return 1


func _update_wounds(v: Dictionary) -> void:
	if wounds.is_empty() or GameSettings.gore == GameSettings.GORE_OFF:
		return
	var skel: Skeleton3D = v["skeleton"]
	var inv := skel.global_transform.affine_inverse()
	var down := (inv.basis * Vector3.DOWN).normalized()
	var by_seg: Dictionary = v["by_seg"]
	if not v.has("wound_last"):
		v["wound_last"] = {}
	var last: Dictionary = v["wound_last"]
	for seg: String in wounds:
		if not by_seg.has(seg) or not (v["segs"] as Dictionary).has(seg):
			continue
		var w := inv * (bodies[seg] as SegmentBody).get_global_transform_interpolated()
		# Unchanged since the last upload (same place, same wounds): skip it.
		var nw := (wounds[seg] as Array).size()
		if last.has(seg) and not _wounds_dirty:
			var prev: Array = last[seg]
			if int(prev[1]) == nw and (prev[0] as Transform3D).origin.distance_squared_to(w.origin) < 0.000004 \
					and (prev[0] as Transform3D).basis.x.distance_squared_to(w.basis.x) < 0.000004 \
					and (prev[0] as Transform3D).basis.y.distance_squared_to(w.basis.y) < 0.000004:
				continue
		last[seg] = [w, nw]
		var pos := PackedVector4Array()
		var dirs := PackedVector4Array()
		for wd: Dictionary in wounds[seg]:
			var p: Vector3 = w * (wd["p"] as Vector3)
			var d: Vector3 = w.basis * (wd["d"] as Vector3)
			pos.append(Vector4(p.x, p.y, p.z, float(wd["r"])))
			dirs.append(Vector4(d.x, d.y, d.z, float(wd["k"])))
		pos.resize(MAX_WOUNDS)
		dirs.resize(MAX_WOUNDS)
		for m: ShaderMaterial in by_seg[seg]:
			m.set_shader_parameter("wounds", pos)
			m.set_shader_parameter("wound_dirs", dirs)
			m.set_shader_parameter("wound_count", (wounds[seg] as Array).size())
			m.set_shader_parameter("down_model", down)


## Called by the room on every rewind this body lies through.
func age_blood(amount: float) -> void:
	blood_age = clampf(blood_age + amount, 0.0, 1.0)
	for v in visuals:
		for m: ShaderMaterial in (v["wound_mats"] as Dictionary).values():
			m.set_shader_parameter("blood_age", blood_age)
	for m: ShaderMaterial in _shared_mats.values():
		m.set_shader_parameter("blood_age", blood_age)


func _drive(v: Dictionary) -> void:
	var skel: Skeleton3D = v["skeleton"]
	var inv := skel.global_transform.affine_inverse()
	var drivers: PackedStringArray = v["drivers"]
	var offsets: Array[Transform3D] = v["offsets"]
	var cache := {}
	# The first time every bone (their local poses settle at rest offsets),
	# afterwards only the bones that start a segment.
	var order: PackedInt32Array = _bone_order
	if bool(v.get("primed", false)) and v.has("roots"):
		order = v["roots"]
	v["primed"] = true
	for i in order:
		var d := drivers[i]
		var w: Transform3D
		if cache.has(d):
			w = cache[d]
		else:
			w = (bodies[d] as SegmentBody).get_global_transform_interpolated()
			cache[d] = w
		skel.set_bone_global_pose(i, inv * w * offsets[i])


## Segment world centre (for aiming in tests and scenarios).
func segment_position(seg: String) -> Vector3:
	return (bodies[seg] as Node3D).global_position
