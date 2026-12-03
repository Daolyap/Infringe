class_name Birds
extends MultiMeshInstance3D
## City birds (owner: "the world should feel alive"). Pigeon flocks pace and
## peck on the pavements near you; walk up, or let something violent happen
## nearby (`scatter`, called by Crowd.alarm), and they burst into the air,
## wheel away and settle somewhere else. Flocks left far behind move to new
## pavements near you. Gulls circle high overhead by day. All of it is ONE
## MultiMesh (one draw); wings flap in the vertex shader (INSTANCE_CUSTOM:
## r flap amount, g phase). Numbers: "birds".

const PIGEON := Color(0.45, 0.46, 0.5)
const GULL := Color(0.92, 0.92, 0.9)

## Per bird: pos, vel, yaw, mode (0 ground, 1 flying, 2 circling), flock,
## timer, gull.
var _b: Array[Dictionary] = []
## Per flock: {home: Vector3, scared_t: float}
var _flocks: Array[Dictionary] = []
var _rng := RandomNumberGenerator.new()
var _t := 0.0
var _relocate_t := 0.0


func _ready() -> void:
	add_to_group("birds")
	# Moved per frame in _process, not by physics: no interpolation.
	physics_interpolation_mode = Node.PHYSICS_INTERPOLATION_MODE_OFF
	_rng.seed = 4242
	multimesh = MultiMesh.new()
	multimesh.transform_format = MultiMesh.TRANSFORM_3D
	multimesh.use_colors = true
	multimesh.use_custom_data = true
	multimesh.mesh = _bird_mesh()
	var flocks := int(Tuning.number("birds.flocks", 6))
	var per := int(Tuning.number("birds.per_flock", 10))
	var gulls := int(Tuning.number("birds.gulls", 10))
	multimesh.instance_count = flocks * per + gulls
	material_override = _material()
	cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	extra_cull_margin = 400.0
	for f in flocks:
		_flocks.append({"home": Vector3.INF, "scared_t": 0.0})
		for i in per:
			_b.append({"pos": Vector3(0, -100, 0), "vel": Vector3.ZERO, "yaw": 0.0, "mode": 0, "flock": f, "t": 0.0, "gull": false})
	for i in gulls:
		var a := TAU * i / gulls
		_b.append({"pos": Vector3(cos(a) * 60.0, 70.0, sin(a) * 60.0), "vel": Vector3.ZERO, "yaw": a, "mode": 2,
			"flock": -1, "t": _rng.randf() * 100.0, "gull": true, "r": _rng.randf_range(40.0, 90.0), "h": _rng.randf_range(55.0, 95.0)})
	for i in _b.size():
		multimesh.set_instance_color(i, GULL if bool(_b[i]["gull"]) else PIGEON * _rng.randf_range(0.8, 1.15))


## Something violent at `at`: every flock within `radius` takes off.
func scatter(at: Vector3, radius: float) -> void:
	for f in _flocks.size():
		var h: Vector3 = _flocks[f]["home"]
		if h != Vector3.INF and h.distance_to(at) < radius:
			_take_off(f, at)


func _take_off(f: int, from: Vector3) -> void:
	if float(_flocks[f]["scared_t"]) > 0.0:
		return
	_flocks[f]["scared_t"] = _rng.randf_range(5.0, 10.0)
	for b in _b:
		if int(b["flock"]) == f and int(b["mode"]) == 0:
			var away := (b["pos"] as Vector3) - from
			away.y = 0.0
			away = away.normalized() if away.length() > 0.1 else Vector3(_rng.randf_range(-1, 1), 0, _rng.randf_range(-1, 1)).normalized()
			b["mode"] = 1
			b["vel"] = away * _rng.randf_range(5.0, 8.0) + Vector3.UP * _rng.randf_range(5.0, 8.0)
	Sfx.at(self, "tk_push", _flocks[f]["home"], {"pitch": 2.6, "volume_db": -10.0})
	# They'll settle on another pavement near you.
	_flocks[f]["home"] = _new_home(_flocks[f]["home"])


func _new_home(near: Vector3) -> Vector3:
	var city := get_tree().get_first_node_in_group("city") as City
	var cam := get_viewport().get_camera_3d()
	if city == null or cam == null:
		return Vector3.INF
	var base := cam.global_position if near == Vector3.INF else near
	for i in 4:
		var p := base + Vector3(_rng.randf_range(-50, 50), 0, _rng.randf_range(-50, 50))
		var s := city.nearest_street(p)
		if s != Vector3.INF and s.distance_to(cam.global_position) > 12.0:
			return s + Vector3(0, 0.15, 0)
	return Vector3.INF


func _process(dt: float) -> void:
	if Voyage.is_aboard(get_tree()):
		visible = false
		return
	visible = true
	_t += dt
	var cam := get_viewport().get_camera_3d()
	if cam == null:
		return
	var eye := cam.global_position
	var player := get_tree().get_first_node_in_group("player") as Node3D
	# Flocks: keep them near you; scare the one you walk into.
	_relocate_t -= dt
	for f in _flocks.size():
		var fl := _flocks[f]
		fl["scared_t"] = maxf(0.0, float(fl["scared_t"]) - dt)
		var h: Vector3 = fl["home"]
		if _relocate_t <= 0.0 and (h == Vector3.INF or h.distance_to(eye) > Tuning.number("birds.keep_m", 90.0)):
			fl["home"] = _new_home(Vector3.INF)
			for b in _b:
				if int(b["flock"]) == f and fl["home"] != Vector3.INF:
					b["pos"] = (fl["home"] as Vector3) + Vector3(_rng.randf_range(-2.5, 2.5), 0, _rng.randf_range(-2.5, 2.5))
					b["mode"] = 0
		elif player and h != Vector3.INF and player.global_position.distance_to(h) < Tuning.number("birds.flee_m", 6.0):
			_take_off(f, player.global_position)
	if _relocate_t <= 0.0:
		_relocate_t = 2.0
	var night := Daylight.night_at(_hour())
	for i in _b.size():
		var b := _b[i]
		var p: Vector3 = b["pos"]
		var flap := 0.0
		match int(b["mode"]):
			0:  # on the ground: pace and peck
				b["t"] = float(b["t"]) - dt
				if float(b["t"]) <= 0.0:
					b["t"] = _rng.randf_range(0.4, 2.0)
					b["yaw"] = float(b["yaw"]) + _rng.randf_range(-1.2, 1.2)
					b["vel"] = Vector3(sin(b["yaw"]), 0, cos(b["yaw"])) * (_rng.randf_range(0.2, 0.6) if _rng.randf() < 0.6 else 0.0)
				p += (b["vel"] as Vector3) * dt
			1:  # flying to the flock's new home
				var home: Vector3 = _flocks[int(b["flock"])]["home"]
				var v: Vector3 = b["vel"]
				if home == Vector3.INF:
					home = p + Vector3(0, 0, 30)
				var to := home - p
				var cruise := Vector3(to.x, 0, to.z).normalized() * 9.0 + Vector3.UP * clampf((home.y + 8.0 - p.y) * 0.6, -4.0, 4.0)
				if to.length() < 10.0:
					cruise = to * 0.9  # glide in
				v = v.lerp(cruise, 1.0 - exp(-1.5 * dt))
				p += v * dt
				b["vel"] = v
				b["yaw"] = atan2(v.x, v.z)
				flap = 1.0 if v.y > -1.0 else 0.3
				if to.length() < 0.6:
					b["mode"] = 0
					p = home + Vector3(_rng.randf_range(-2.0, 2.0), 0, _rng.randf_range(-2.0, 2.0))
					b["vel"] = Vector3.ZERO
			2:  # gulls wheeling high
				b["t"] = float(b["t"]) + dt
				var r := float(b["r"])
				var a := float(b["t"]) * 9.0 / r
				p = Vector3(eye.x + cos(a) * r, float(b["h"]) + sin(a * 2.3) * 4.0, eye.z + sin(a) * r)
				b["yaw"] = a + PI
				flap = 0.35 + 0.65 * maxf(0.0, sin(float(b["t"]) * 0.7))
		b["pos"] = p
		var hide := bool(b["gull"]) and night > 0.5
		var sc := 1.6 if bool(b["gull"]) else 1.0
		var xf := Transform3D(Basis(Vector3.UP, float(b["yaw"])).scaled(Vector3.ONE * sc), p)
		if hide:
			xf = Transform3D(Basis(), Vector3(0, -500, 0))  # gulls roost at night (a zero scale is a degenerate transform)
		multimesh.set_instance_transform(i, xf)
		multimesh.set_instance_custom_data(i, Color(flap, float(i) * 0.37, 0, 0))


func _hour() -> float:
	var d := get_tree().get_first_node_in_group("daylight")
	return float(d.get("hour")) if d else 12.0


## A small low-poly bird, 0.34 m: a body, a head, a tail, two wings
## (vertices with |x| > 0.06 are wing and flap in the shader).
static func _bird_mesh() -> ArrayMesh:
	var st := SurfaceTool.new()
	st.begin(Mesh.PRIMITIVE_TRIANGLES)
	var body := [Vector3(0, 0.1, 0.17), Vector3(0.06, 0.08, 0.0), Vector3(-0.06, 0.08, 0.0), Vector3(0, 0.14, -0.02),
		Vector3(0, 0.03, -0.02), Vector3(0, 0.08, -0.16)]
	var tris := [[0, 1, 3], [0, 3, 2], [0, 4, 1], [0, 2, 4], [5, 3, 1], [5, 2, 3], [5, 1, 4], [5, 4, 2]]
	for t: Array in tris:
		var p0: Vector3 = body[t[0]]
		var p1: Vector3 = body[t[1]]
		var p2: Vector3 = body[t[2]]
		var n := (p1 - p0).cross(p2 - p0).normalized()
		for k: int in t:
			st.set_normal(n)
			st.add_vertex(body[k])
	for side: float in [-1.0, 1.0]:
		var w := [Vector3(0.05 * side, 0.1, 0.06), Vector3(0.05 * side, 0.1, -0.06), Vector3(0.24 * side, 0.11, -0.03)]
		for pass_i in 2:
			var order := [0, 1, 2] if (side > 0.0) == (pass_i == 0) else [0, 2, 1]
			for k: int in order:
				st.set_normal(Vector3.UP if pass_i == 0 else Vector3.DOWN)
				st.add_vertex(w[k])
	return st.commit()


static var _mat: ShaderMaterial


static func _material() -> ShaderMaterial:
	if _mat == null:
		var sh := Shader.new()
		sh.code = """shader_type spatial;
render_mode cull_disabled;
void vertex() {
	float wing = smoothstep(0.05, 0.08, abs(VERTEX.x));
	float flap = INSTANCE_CUSTOM.r;
	float a = sin(TIME * mix(3.0, 22.0, flap) + INSTANCE_CUSTOM.g * 6.2831) * mix(0.05, 0.9, flap) * wing;
	VERTEX.y += a * abs(VERTEX.x) * 1.8;
	// Pecking on the ground: the head bobs.
	VERTEX.y -= (1.0 - flap) * step(0.12, VERTEX.z) * max(0.0, sin(TIME * 5.0 + INSTANCE_CUSTOM.g * 6.2831)) * 0.06;
}
void fragment() {
	ALBEDO = COLOR.rgb;
	ROUGHNESS = 0.9;
}"""
		_mat = ShaderMaterial.new()
		_mat.shader = sh
	return _mat
