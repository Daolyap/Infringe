class_name IceStatue
extends RigidBody3D
## A person frozen solid (Frost): one rigid body in the pose they died in,
## frosted over, ~75 kg, toppling on its own. A hard enough knock (its own
## change of velocity past `frost.shatter_dv`: a punch, a throw, a hard fall,
## a car) shatters it into frozen chunks: ice shards and frozen meat
## (Gibs), a crack and a tinkle of ice. Statues rest under PhysicsLod.

static var _ice: StandardMaterial3D

var _last_v := Vector3.ZERO
var _age := 0.0
var _size := Vector3.ONE


## Freeze `r` (killing them; blame is the caller's) into a statue.
static func make(r: Ragdoll) -> IceStatue:
	if not is_instance_valid(r) or not r.is_inside_tree():
		return null
	if _ice == null:
		_ice = StandardMaterial3D.new()
		_ice.albedo_color = Color(0.72, 0.84, 0.95, 0.9)
		_ice.transparency = BaseMaterial3D.TRANSPARENCY_ALPHA
		_ice.roughness = 0.08
		_ice.metallic = 0.15
		_ice.rim_enabled = true
		_ice.rim = 0.6
		_ice.emission_enabled = true
		_ice.emission = Color(0.25, 0.4, 0.6)
		_ice.emission_energy_multiplier = 0.25
	var centre := r.segment_position("torso_lower")
	if r.is_alive():
		r.kill()
	var space := Transform3D(Basis(), centre)
	var mi := CorpseKeeper.posed_mesh(r, space)
	var s := IceStatue.new()
	s.name = "IceStatue"
	s.mass = 75.0
	s.transform = space  # the parent (the city, the world) sits at the origin
	if mi:
		for i in mi.get_surface_override_material_count():
			mi.set_surface_override_material(i, null)
		mi.material_override = _ice
		mi.transform = Transform3D.IDENTITY
		s.add_child(mi)
		var aabb := mi.mesh.get_aabb()
		s._size = aabb.size
		var cs := CollisionShape3D.new()
		var box := BoxShape3D.new()
		box.size = aabb.size * Vector3(0.7, 0.95, 0.7)
		cs.shape = box
		cs.position = aabb.get_center()
		s.add_child(cs)
	var parent := r.get_parent()
	parent.add_child(s)
	s.linear_velocity = (r.bodies["torso_lower"] as RigidBody3D).linear_velocity if r.bodies.has("torso_lower") else Vector3.ZERO
	s._last_v = s.linear_velocity
	var lod := s.get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		var one: Array[RigidBody3D] = [s]
		lod.track("debris", s, one, true)
	Sfx.at(s, "glass", centre, {"pitch": 1.4, "volume_db": -6.0})
	r.queue_free()
	return s


func _ready() -> void:
	add_to_group("statues")
	# Budget: past `frost.max_statues` the oldest shatters (it reads better
	# than vanishing, and every statue is a mesh and a body).
	var all := get_tree().get_nodes_in_group("statues")
	if all.size() > int(Tuning.number("frost.max_statues", 30)):
		var oldest: IceStatue = null
		for n in all:
			var s := n as IceStatue
			if s != self and not s.is_queued_for_deletion() and (oldest == null or s._age > oldest._age):
				oldest = s
		if oldest:
			oldest.shatter.call_deferred()


func _physics_process(dt: float) -> void:
	_age += dt
	if freeze:
		_last_v = Vector3.ZERO
		return
	var v := linear_velocity
	var change := v - _last_v
	_last_v = v
	if _age > 0.3 and change.length() > Tuning.number("frost.shatter_dv", 5.5):
		shatter(change)


## Into pieces: shards of ice and frozen meat flung out from where it broke.
func shatter(push := Vector3.ZERO) -> void:
	if is_queued_for_deletion():
		return
	var at := global_position
	var gibs := get_tree().get_first_node_in_group("gibs") as Gibs
	if gibs:
		var n := int(Tuning.number("frost.shards", 22))
		for i in n:
			var off := Vector3(randf_range(-0.5, 0.5) * _size.x, randf_range(-0.5, 0.5) * _size.y, randf_range(-0.5, 0.5) * _size.z)
			var p := global_transform * off
			var v := (off.normalized() * randf_range(3.0, 7.0)) + Vector3.UP * randf_range(1.0, 4.0) + push * 0.3
			gibs.spawn("ice" if i % 3 != 0 else "chunk", p, v)
	var vx := get_tree().get_first_node_in_group("voxels") as Voxels
	if vx:
		vx.burst(at, _size * 0.45, Color(0.7, 0.88, 1.0), 120, push + Vector3.UP * 3.0, 0.11)
	Sfx.at(self, "glass", at, {"volume_db": 4.0})
	Sfx.at(self, "shatter", at, {"pitch": 1.3})
	var lod := get_tree().get_first_node_in_group("physics_lod") as PhysicsLod
	if lod:
		lod.wake_sphere(at, 3.0)
	queue_free()
