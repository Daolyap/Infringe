class_name HeatVision
extends Node3D
## Power 4, heat vision (M6, the first energy power). Hold LMB: a searing
## beam from your eyes to whatever you look at. It cuts: every few ticks it
## puts `laser.j_per_s` into the body part it crosses, and damage builds up
## per part (BodyDamage `taken`), so held on a limb it slices it off, on a
## neck it takes the head; it sets cars burning (Fires), breaks street
## furniture, chips buildings and leaves scorch marks. It heats up while on
## (`laser.max_s`), and past that it locks until it cools (`laser.cool_s`).
## Everything it hurts is blamed on you.

const COLOUR := Color(1.0, 0.25, 0.08)
const SCORCH_MAX := 80

var reaper: Reaper
var heat := 0.0       ## 0..1; at 1 it locks until cooled
var locked := false
var on := false
var _mesh: MeshInstance3D
var _cyl: CylinderMesh
var _mat: ShaderMaterial
var _light: OmniLight3D
var _sound: AudioStreamPlayer3D
var _tick := 0
var _dose: Dictionary = {}   # prop body / building id -> seconds under the beam
var _scorches: Array[Decal] = []
var _scorch_tex: Texture2D
var _scorch_t := 0.0


func _ready() -> void:
	reaper = get_parent() as Reaper
	top_level = true
	_cyl = CylinderMesh.new()
	_cyl.top_radius = 0.09     # the far end (the cylinder's +Y points along the beam)
	_cyl.bottom_radius = 0.004  # thin at your eyes, or it fills the view
	_cyl.height = 1.0
	_cyl.radial_segments = 8
	_cyl.cap_top = false
	_cyl.cap_bottom = false
	_mat = ShaderMaterial.new()
	_mat.shader = preload("res://shaders/beam.gdshader")
	_mat.set_shader_parameter("colour", COLOUR)
	_mat.set_shader_parameter("flow", 3.0)
	_mesh = MeshInstance3D.new()
	_mesh.mesh = _cyl
	_mesh.material_override = _mat
	_mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_mesh.visible = false
	add_child(_mesh)
	_light = OmniLight3D.new()
	_light.light_color = Color(1.0, 0.45, 0.15)
	_light.omni_range = 5.0
	_light.light_energy = 0.0
	add_child(_light)
	_sound = AudioStreamPlayer3D.new()
	_sound.stream = Synth.laser()
	_sound.unit_size = 10.0
	_sound.bus = "Sfx" if AudioServer.get_bus_index("Sfx") != -1 else "Master"
	add_child(_sound)
	var g := Gradient.new()
	g.colors = PackedColorArray([Color(0.02, 0.015, 0.01, 0.95), Color(0.05, 0.03, 0.02, 0.6), Color(0, 0, 0, 0)])
	g.offsets = PackedFloat32Array([0.0, 0.45, 1.0])
	var gt := GradientTexture2D.new()
	gt.gradient = g
	gt.fill = GradientTexture2D.FILL_RADIAL
	gt.fill_from = Vector2(0.5, 0.5)
	gt.fill_to = Vector2(0.5, 0.0)
	_scorch_tex = gt


func _exit_tree() -> void:
	if _sound:
		_sound.stop()


func _physics_process(dt: float) -> void:
	var want := reaper.power == "laser" and bool(reaper.intent.get("primary", false)) and not locked and not reaper.restrained
	if want:
		heat = minf(1.0, heat + dt / maxf(Tuning.number("laser.max_s", 4.0), 0.1))
		if heat >= 1.0:
			locked = true
			Sfx.at(self, "tk_push", reaper.global_position, {"pitch": 2.0, "volume_db": -6.0})
		_fire(dt)
	else:
		heat = maxf(0.0, heat - dt / maxf(Tuning.number("laser.cool_s", 2.5), 0.1))
		if locked and heat <= 0.0:
			locked = false
		if on:
			_stop()


func _stop() -> void:
	on = false
	_mesh.visible = false
	_light.light_energy = 0.0
	_sound.stop()


func _fire(dt: float) -> void:
	var cam := reaper.camera
	var eye := cam.global_position + cam.global_basis * Vector3(0.0, -0.1, -0.7)
	var dir := -cam.global_basis.z
	var q := PhysicsRayQueryParameters3D.create(cam.global_position, cam.global_position + dir * Tuning.number("laser.reach", 90.0), 1 | 2 | 4 | 64)
	q.exclude = [reaper.get_rid()]
	var hit := get_world_3d().direct_space_state.intersect_ray(q)
	var end: Vector3 = hit["position"] if not hit.is_empty() else cam.global_position + dir * Tuning.number("laser.reach", 90.0)
	if not on:
		on = true
		_mesh.visible = true
		_sound.play()
	# The beam: a thin bright line from just under your eyes to what it meets.
	var span := end - eye
	var len := span.length()
	_cyl.height = maxf(len, 0.01)
	var y := span / maxf(len, 0.001)
	var x := y.cross(Vector3.UP if absf(y.y) < 0.95 else Vector3.RIGHT).normalized()
	var z := x.cross(y)
	_mesh.global_transform = Transform3D(Basis(x, y, z), eye + span * 0.5)
	_mat.set_shader_parameter("intensity", 5.0 + FxRng.randf() * 1.5)
	_light.global_position = end - dir * 0.3
	_light.light_energy = 3.0 + FxRng.randf()
	_sound.global_position = end
	reaper.add_shake(0.002)
	if hit.is_empty():
		return
	_tick += 1
	if _tick % 3 != 0:
		return
	var step := dt * 3.0
	var col: Object = hit["collider"]
	var normal: Vector3 = hit["normal"]
	if col is SegmentBody:
		var sb := col as SegmentBody
		Conscience.blame(sb.ragdoll)
		sb.ragdoll.take_hit(sb.segment, Tuning.number("laser.j_per_s", 9000.0) * step, true, end, dir, dir * 4.0)
		var cs := get_tree().get_first_node_in_group("conscience") as Conscience
		if cs:
			cs.violence(end, 3.0, 2.0)
	elif col is RigidBody3D and (col as RigidBody3D).is_in_group("cars"):
		var fires := get_tree().get_first_node_in_group("fires") as Fires
		if fires:
			fires.hurt(col as RigidBody3D, Tuning.number("laser.car_dmg_per_s", 14.0) * step)
		_scorch(end, normal)
	elif col is PropBody:
		var id := (col as Object).get_instance_id()
		_dose[id] = float(_dose.get(id, 0.0)) + step
		if float(_dose[id]) > Tuning.number("laser.prop_s", 0.6):
			_dose[id] = 0.0
			(col as PropBody).smash(end, 0.6, -normal * 2.0, 1)
	elif col is CityBuilding:
		var id2 := (col as Object).get_instance_id()
		_dose[id2] = float(_dose.get(id2, 0.0)) + step
		if float(_dose[id2]) > Tuning.number("laser.wall_s", 1.5):
			_dose[id2] = 0.0
			(col as CityBuilding).damage(end, 0.8, dir * 2.0)
		_scorch(end, normal)
	else:
		_scorch(end, normal)


## A burn mark where it touches the world (pooled, oldest reused).
func _scorch(at: Vector3, normal: Vector3) -> void:
	_scorch_t -= 1.0
	if _scorch_t > 0.0:
		return
	_scorch_t = 2.0  # one mark every couple of hits: a burnt trail
	var d: Decal
	if _scorches.size() < SCORCH_MAX:
		d = Decal.new()
		d.texture_albedo = _scorch_tex
		d.size = Vector3(0.6, 0.5, 0.6)
		reaper.get_parent().add_child(d)
		_scorches.append(d)
	else:
		d = _scorches.pop_front()
		_scorches.append(d)
	if not is_instance_valid(d) or not d.is_inside_tree():
		return
	var up := normal if normal.length() > 0.1 else Vector3.UP
	var side := up.cross(Vector3.FORWARD if absf(up.z) < 0.9 else Vector3.RIGHT).normalized()
	d.global_transform = Transform3D(Basis(side, up, side.cross(up)), at)
