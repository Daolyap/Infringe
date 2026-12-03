class_name MindControl
extends Node3D
## Power 8, mind control (owner, 2026-12-02). Hold LMB on a person for
## `mind.take_s`: a violet thread from your hand to their head, then they're
## yours for `mind.duration_s` (their eyes glow). A civilian goes for the
## nearest people with their bare hands; an officer turns their gun on their
## own side and the crowd. What thralls do is on you (they're blamed on you
## through a violence zone round them). When it wears off, a civilian drops
## dazed; an officer knows exactly who did it and comes for you.
## At most `mind.max` at once; a rival's mind is shut to you. "mind" tuning.

const VIOLET := Color(0.72, 0.4, 1.0)

var reaper: Reaper
## [ragdoll WeakRef, controller (Civilian/Police), seconds left, strike countdown, glow light]
var thralls: Array = []
var _aim: Ragdoll = null
var _aim_t := 0.0
var _thread: MeshInstance3D
var _rng := RandomNumberGenerator.new()


func _ready() -> void:
	reaper = get_parent() as Reaper
	_rng.seed = 808
	_thread = MeshInstance3D.new()
	var cm := CylinderMesh.new()
	cm.top_radius = 0.012
	cm.bottom_radius = 0.012
	cm.height = 1.0
	cm.radial_segments = 6
	_thread.mesh = cm
	var m := StandardMaterial3D.new()
	m.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	m.albedo_color = VIOLET
	m.blend_mode = BaseMaterial3D.BLEND_MODE_ADD
	_thread.material_override = m
	_thread.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_thread.visible = false
	_thread.top_level = true
	add_child(_thread)


func is_thrall(r: Ragdoll) -> bool:
	for t: Array in thralls:
		if (t[0] as WeakRef).get_ref() == r:
			return true
	return false


func _physics_process(dt: float) -> void:
	_channel(dt)
	_thralls_step(dt)


func _channel(dt: float) -> void:
	var want := reaper.power == "mind" and bool(reaper.intent.get("primary", false)) and not reaper.restrained
	var target: Ragdoll = _pick() if want else null
	if target == null or target != _aim:
		_aim = target
		_aim_t = 0.0
	_thread.visible = target != null
	if target == null:
		return
	_aim_t += dt
	var head := target.segment_position("head") if target.bodies.has("head") else target.home.origin + Vector3.UP * 1.6
	var hand := reaper.camera.global_position + reaper.camera.global_basis * Vector3(0.3, -0.35, -0.6)
	var mid := (hand + head) * 0.5
	var len := hand.distance_to(head)
	var up := (head - hand).normalized()
	var side := up.cross(Vector3.FORWARD if absf(up.y) > 0.9 else Vector3.UP).normalized()
	var b := Basis(side, up, side.cross(up).normalized())
	_thread.global_transform = Transform3D(b.scaled(Vector3(1.0 + sin(_aim_t * 40.0) * 0.5, len, 1.0)), mid)
	if _aim_t >= Tuning.number("mind.take_s", 0.7):
		enthral(target)
		_aim = null
		_aim_t = 0.0


## The living person nearest your aim, within reach, not already yours.
func _pick() -> Ragdoll:
	var cam := reaper.camera
	var fwd := -cam.global_basis.z
	var best: Ragdoll = null
	var bs := -1.0
	var reach := Tuning.number("mind.reach", 40.0)
	for n in get_tree().get_nodes_in_group("ragdolls"):
		var r := n as Ragdoll
		if not r.is_alive() or r.dying or is_thrall(r) or Conscience.role_of(r) == "" or float(r.get_meta("armour", 1.0)) < 1.0:
			continue
		var to := r.segment_position("head") - cam.global_position if r.bodies.has("head") else r.home.origin - cam.global_position
		var d := to.length()
		if d > reach:
			continue
		var cosang := fwd.dot(to / maxf(d, 0.01))
		if cosang > 0.985 and cosang > bs:
			bs = cosang
			best = r
	return best


## Take `r`. Returns false if it can't be done.
func enthral(r: Ragdoll) -> bool:
	if r == null or not r.is_alive() or is_thrall(r) or float(r.get_meta("armour", 1.0)) < 1.0:
		return false
	var ctl: Node = null
	for c in r.get_children():
		if c is Civilian and not (c is Rival):
			ctl = c
	if ctl == null:
		return false
	while thralls.size() >= int(Tuning.number("mind.max", 3)):
		_release(thralls.pop_front())
	var glow := OmniLight3D.new()
	glow.light_color = VIOLET
	glow.omni_range = 1.6
	glow.light_energy = 2.2
	r.add_child(glow)
	if ctl is Police:
		var p := ctl as Police
		p.hostile_to_player = false
		p.foe = null
		p.foes.clear()
		p.set("_contact", true)
	else:
		(ctl as Civilian).state = "thrall"
		(ctl as Civilian).activity = ""
	thralls.append([weakref(r), ctl, Tuning.number("mind.duration_s", 20.0), 0.5, glow])
	Sfx.at(r, "power_switch", r.segment_position("head"), {"pitch": 0.6})
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h and _rng.randf() < 0.3:
		h.speak("mind", "Their minds are so small. So easy to wear.")
	return true


func _release(t: Array) -> void:
	var r := (t[0] as WeakRef).get_ref() as Ragdoll
	var glow := t[4] as Node
	if is_instance_valid(glow):
		glow.queue_free()
	if r == null or not is_instance_valid(r) or not r.is_alive():
		return
	var ctl := t[1] as Node
	if not is_instance_valid(ctl):
		return
	if ctl is Police:
		(ctl as Police).provoke()  # they know who did it
	else:
		var c := ctl as Civilian
		c.state = "calm"
		r.knock_out(1.5)
		c.alarm(r.home.origin, 0.3)


func _thralls_step(dt: float) -> void:
	if thralls.is_empty():
		return
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	var kept: Array = []
	for t: Array in thralls:
		var r := (t[0] as WeakRef).get_ref() as Ragdoll
		if r == null or not is_instance_valid(r) or not r.is_alive() or r.dying:
			_release(t)
			continue
		t[2] = float(t[2]) - dt
		if float(t[2]) <= 0.0:
			_release(t)
			continue
		var glow := t[4] as OmniLight3D
		if is_instance_valid(glow) and r.bodies.has("head"):
			glow.global_position = r.segment_position("head")
		if cs:
			cs.violence(r.home.origin, 7.0, 0.6)  # what they do is on you
		var ctl := t[1] as Node
		if ctl is Police:
			_police_thrall(ctl as Police, r)
		else:
			_civilian_thrall(ctl as Civilian, r, t, dt)
		kept.append(t)
	thralls = kept


## An officer: everyone near is a foe (other officers first).
func _police_thrall(p: Police, r: Ragdoll) -> void:
	if p.foe != null and is_instance_valid(p.foe) and p.foe.is_alive():
		return
	var near: Array[Ragdoll] = []
	for n in get_tree().get_nodes_in_group("ragdolls"):
		var o := n as Ragdoll
		if o == r or not o.is_alive() or o.dying or is_thrall(o) or Conscience.role_of(o) == "":
			continue
		if o.home.origin.distance_to(r.home.origin) < 35.0:
			near.append(o)
	near.sort_custom(func(a: Ragdoll, b: Ragdoll) -> bool:
		var pa := 0 if Conscience.role_of(a) == "police" else 1
		var pb := 0 if Conscience.role_of(b) == "police" else 1
		if pa != pb:
			return pa < pb
		return a.home.origin.distance_to(r.home.origin) < b.home.origin.distance_to(r.home.origin))
	p.foes = near
	p.hostile_to_player = false


## A civilian: run at the nearest person and beat them.
func _civilian_thrall(c: Civilian, r: Ragdoll, t: Array, dt: float) -> void:
	c.state = "thrall"
	var me := r.home.origin
	var best: Ragdoll = null
	var bd := 30.0
	for n in get_tree().get_nodes_in_group("ragdolls"):
		var o := n as Ragdoll
		if o == r or not o.is_alive() or is_thrall(o) or Conscience.role_of(o) == "":
			continue
		var d := o.home.origin.distance_to(me)
		if d < bd:
			bd = d
			best = o
	if best == null:
		c._walk(Vector3.ZERO, 0.0, dt)
		return
	var to := best.segment_position("torso_upper") - me
	to.y = 0.0
	if to.length() > 1.35:
		c._walk(to.normalized(), Tuning.number("mind.run_speed", 5.5), dt, to)
		return
	c._walk(Vector3.ZERO, 0.0, dt, to)
	t[3] = float(t[3]) - dt
	if float(t[3]) > 0.0:
		return
	t[3] = Tuning.number("mind.strike_s", 0.75)
	if c.anim:
		c.anim.play("zombie_punch" if _rng.randf() < 0.6 else "zombie_punch_2", 1.4, "full", 0.05)
	var seg := "head" if _rng.randf() < 0.5 else "torso_upper"
	if not best.bodies.has(seg):
		seg = "torso_upper"
	var dir := to.normalized()
	Conscience.blame(best)
	best.take_hit(seg, Tuning.number("mind.strike_j", 1800.0), true, best.segment_position(seg), dir, dir * 7.0)
	Sfx.at(best, "punch_hit", best.segment_position(seg))


func clear() -> void:
	for t: Array in thralls:
		_release(t)
	thralls.clear()
