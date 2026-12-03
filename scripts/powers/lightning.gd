class_name Lightning
extends Node3D
## Power 6, chain lightning (M6). Hold LMB: a bolt leaps from your hand to
## the person (or car) nearest your aim, then jumps on to the next nearest,
## up to `lightning.chain` links within `lightning.jump_m`. People held in it
## jerk and burn (`lightning.j_per_s` into the torso each tick, small random
## jolts, burn wounds) and die smoking; cars catch fire and carry the chain.
## It runs on a charge. Everything it hurts is on you. "lightning" tuning.

const COLOUR := Color(0.65, 0.8, 1.0)

var reaper: Reaper
var heat := 0.0
var locked := false
var on := false
var _mesh: MeshInstance3D
var _im: ImmediateMesh
var _mat: StandardMaterial3D
var _light: OmniLight3D
var _sound: AudioStreamPlayer3D
var _tick := 0
var _chain: Array = []   # [Object, point] from the hand outward


func _ready() -> void:
	reaper = get_parent() as Reaper
	_im = ImmediateMesh.new()
	_mat = StandardMaterial3D.new()
	_mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	_mat.albedo_color = Color(0.85, 0.92, 1.0)
	_mat.emission_enabled = true
	_mat.emission = COLOUR
	_mat.emission_energy_multiplier = 6.0
	_mat.vertex_color_use_as_albedo = true
	_mat.cull_mode = BaseMaterial3D.CULL_DISABLED
	_mat.blend_mode = BaseMaterial3D.BLEND_MODE_ADD  # light, not a solid
	_mesh = MeshInstance3D.new()
	_mesh.mesh = _im
	_mesh.material_override = _mat
	_mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_mesh.top_level = true
	add_child(_mesh)
	_light = OmniLight3D.new()
	_light.light_color = COLOUR
	_light.omni_range = 9.0
	_light.light_energy = 0.0
	_light.top_level = true
	add_child(_light)
	_sound = AudioStreamPlayer3D.new()
	_sound.stream = Synth.laser()
	_sound.pitch_scale = 0.55
	_sound.unit_size = 14.0
	_sound.volume_db = 2.0
	_sound.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	add_child(_sound)


func _exit_tree() -> void:
	if _sound:
		_sound.stop()


func _physics_process(dt: float) -> void:
	var want := reaper.power == "lightning" and bool(reaper.intent.get("primary", false)) and not locked and not reaper.restrained
	if want:
		heat = minf(1.0, heat + dt / maxf(Tuning.number("lightning.max_s", 4.0), 0.1))
		if heat >= 1.0:
			locked = true
		_zap(dt)
	else:
		heat = maxf(0.0, heat - dt / maxf(Tuning.number("lightning.cool_s", 3.0), 0.1))
		if locked and heat <= 0.0:
			locked = false
		if on:
			on = false
			_im.clear_surfaces()
			_light.light_energy = 0.0
			_sound.stop()


## Pick the chain: the target nearest the aim line, then the nearest next.
func _pick(cam: Camera3D) -> Array:
	var from := cam.global_position
	var dir := -cam.global_basis.z
	var reach := Tuning.number("lightning.reach", 35.0)
	var best: Object = null
	var best_score := INF
	var cands: Array = []
	for n in get_tree().get_nodes_in_group("ragdolls"):
		var r := n as Ragdoll
		if r.is_alive() and float(r.get_meta("armour", 1.0)) >= 1.0 and r.bodies.has("torso_upper"):
			cands.append([r, r.segment_position("torso_upper")])
	for n in get_tree().get_nodes_in_group("cars"):
		cands.append([n, (n as Node3D).global_position + Vector3.UP * 0.8])
	for c: Array in cands:
		var p: Vector3 = c[1]
		var rel := p - from
		var along := rel.dot(dir)
		if along < 1.0 or along > reach:
			continue
		var off := (rel - dir * along).length()
		if off > along * 0.18 + 1.0:
			continue  # inside a cone round the aim
		var score := off * 3.0 + along * 0.1
		if score < best_score:
			best_score = score
			best = c[0]
	if best == null:
		return []
	var chain: Array = [[best, _point_of(best)]]
	var jump := Tuning.number("lightning.jump_m", 7.0)
	for i in int(Tuning.number("lightning.chain", 5)) - 1:
		var last: Vector3 = chain[chain.size() - 1][1]
		var next: Object = null
		var nd := jump
		for c: Array in cands:
			var o: Object = c[0]
			var taken := false
			for e: Array in chain:
				if e[0] == o:
					taken = true
					break
			if taken:
				continue
			var d := (c[1] as Vector3).distance_to(last)
			if d < nd:
				nd = d
				next = o
		if next == null:
			break
		chain.append([next, _point_of(next)])
	return chain


func _point_of(o: Object) -> Vector3:
	if o is Ragdoll:
		return (o as Ragdoll).segment_position("torso_upper")
	return (o as Node3D).global_position + Vector3.UP * 0.8


func _zap(dt: float) -> void:
	var cam := reaper.camera
	var hand := cam.global_position + cam.global_basis * Vector3(0.3, -0.35, -0.8)
	_tick += 1
	if _tick % 4 == 1 or _chain.is_empty():
		_chain = _pick(cam)  # re-pick a few times a second: the bolt wanders
	if not on:
		on = true
		_sound.play()
	var pts: Array[Vector3] = [hand]
	var kept: Array = []
	for e: Array in _chain:
		if is_instance_valid(e[0]):
			e[1] = _point_of(e[0])
			pts.append(e[1])
			kept.append(e)
	_chain = kept
	if pts.size() == 1:
		# Nothing to hold: it crackles out into the air ahead.
		pts.append(cam.global_position - cam.global_basis.z * 6.0 + Vector3(FxRng.randf_range(-1, 1), FxRng.randf_range(-0.5, 0.5), 0))
	_draw(pts)
	_light.global_position = pts[pts.size() - 1]
	_light.light_energy = 2.0 + FxRng.randf() * 4.0
	_sound.global_position = pts[1]
	if _tick % 3 != 0:
		return
	var step := dt * 3.0
	for e: Array in _chain:
		var o: Object = e[0]
		if o is Ragdoll:
			_shock(o as Ragdoll, step)
		elif o is RigidBody3D:
			var fires := get_tree().get_first_node_in_group("fires") as Fires
			if fires:
				fires.hurt(o as RigidBody3D, Tuning.number("lightning.car_dmg_per_s", 18.0) * step)
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs and _chain.size() > 0:
		cs.violence(pts[pts.size() - 1], 6.0, 2.0)


## Held in the current: jerking, burning, dying.
func _shock(r: Ragdoll, step: float) -> void:
	Conscience.blame(r)
	var segs := ["torso_upper", "torso_lower", "upperarm_l", "upperarm_r", "thigh_l", "thigh_r", "head"]
	var s: String = segs[int(FxRng.randf() * segs.size()) % segs.size()]
	if not r.bodies.has(s):
		s = "torso_upper"
	var jolt := Vector3(FxRng.randf_range(-1, 1), FxRng.randf_range(0.2, 1.2), FxRng.randf_range(-1, 1)) * 40.0
	r.take_hit(s, Tuning.number("lightning.j_per_s", 1400.0) * step, false, r.segment_position(s), jolt.normalized(), jolt)
	r.knock_out(0.6)
	if r.bodies.has(s):
		r.add_wound(s, r.segment_position(s), Vector3.ZERO, 0.05, Ragdoll.BLUNT)  # a scorched bruise


## Jagged bolts between the points: each segment split into kinks that
## jump about every tick, drawn as ribbons turned to face you (GPU lines are
## a pixel wide): a bright core and a fainter, wilder fork.
func _draw(pts: Array[Vector3]) -> void:
	_im.clear_surfaces()
	var cam := reaper.camera
	var eye := cam.global_position
	_im.surface_begin(Mesh.PRIMITIVE_TRIANGLES)
	for pass_i in 2:
		var col := Color(0.85, 0.92, 1.0) if pass_i == 0 else Color(0.35, 0.5, 1.0)
		var w := 0.05 if pass_i == 0 else 0.025
		for i in pts.size() - 1:
			var a: Vector3 = pts[i]
			var b: Vector3 = pts[i + 1]
			var n := maxi(4, int(a.distance_to(b) / 0.6))
			var prev := a
			for k in range(1, n + 1):
				var t := float(k) / n
				var p := a.lerp(b, t)
				if k < n:
					var amp := 0.35 * sin(t * PI) * (1.0 + pass_i)
					p += Vector3(FxRng.randf_range(-amp, amp), FxRng.randf_range(-amp, amp), FxRng.randf_range(-amp, amp))
				var along := p - prev
				# A steady width on screen: thin by your hand, thicker far off.
				var side := along.cross(eye - prev).normalized() * w * clampf(prev.distance_to(eye) / 8.0, 0.12, 1.6)
				for v: Vector3 in [prev - side, prev + side, p + side, prev - side, p + side, p - side]:
					_im.surface_set_color(col)
					_im.surface_add_vertex(v)
				prev = p
	_im.surface_end()
