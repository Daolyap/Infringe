class_name Conscience
extends Node
## Binds the morality and heat rules (scripts/sim) to what happens in the
## world. Hears every body (registration group "conscience"): who died, what
## they were (`Ragdoll` meta "role": civilian, police, guilty; untagged bench
## bodies don't count), and what was done to the dead. Building damage comes
## from the buildings themselves (`on_shattered`).
##
## Acts go to `morality` and `heat`; `innocent_died` carries how the death
## should feel (Morality.innocent_feel) to the presentation (Desensitisation).

signal innocent_died(feel: float, at: Vector3)
signal acted(act: String, at: Vector3)

var morality := Morality.new()
var heat := Heat.new()
var _hurt_t := {}        # ragdoll id -> last innocent_hurt time (s)
var _mutilate_t := {}    # ragdoll id -> last mutilate time
var _buildings := {}     # building id -> {t: last property time, collapsed: bool}
var _clock := 0.0


func _ready() -> void:
	add_to_group("conscience")
	DebugHook.pick(self, "Morality", "Set corruption", ["-80 (Saviour)", "0", "+40", "+80 (Destroyer)"], func(i: int) -> String:
		morality.value = [-80.0, 0.0, 40.0, 80.0][i]
		morality.changed.emit(morality.value, 0.0, "debug")
		return "Corruption %+.0f (%s)" % [morality.value, morality.stage()])
	DebugHook.pick(self, "Morality", "Set heat", ["0", "1 star", "3 stars", "5 stars"], func(i: int) -> String:
		heat.clear()
		heat.add([0.0, 1.0, 3.0, 5.0][i])
		return "Heat %d" % heat.stars())


static func role_of(r: Ragdoll) -> String:
	return str(r.get_meta("role", ""))


## Every body registers; untagged ones (bench bodies) are ignored when
## something happens, since roles are set just after a body is built.
func register(r: Ragdoll) -> void:
	var id := r.get_instance_id()
	r.died.connect(func() -> void:
		if is_instance_valid(r):
			_on_death(r))
	r.hit_taken.connect(func(_s: String, e: float, _p: Vector3, _d: Vector3) -> void:
		if not is_instance_valid(r) or e < 40.0:
			return
		if r.is_alive():
			if _clock - float(_hurt_t.get(id, -9.0)) > 1.0:
				_hurt_t[id] = _clock
				_act("innocent_hurt" if role_of(r) == "civilian" else ("police_hurt" if role_of(r) == "police" else ""), r))
	var desecrate := func() -> void:
		if is_instance_valid(r) and not r.is_alive() and role_of(r) == "civilian":
			if _clock - float(_mutilate_t.get(id, -9.0)) > 1.5:
				_mutilate_t[id] = _clock
				_act("mutilate", r)
	r.severed.connect(func(_s: String, _p: Node3D) -> void: desecrate.call())
	r.burst.connect(func(_s: String, _p: Vector3, _d: Vector3, _e: float) -> void: desecrate.call())


func _on_death(r: Ragdoll) -> void:
	var at := r.segment_position("torso_upper")
	match role_of(r):
		"civilian":
			var feel := morality.innocent_feel()  # how it lands, judged before it corrupts you further
			_act("innocent_kill", r)
			innocent_died.emit(feel, at)
		"police":
			_act("police_kill", r)
		"guilty":
			_act("guilty_kill", r)


func _act(what: String, r: Node3D = null, at := Vector3.ZERO) -> void:
	if what == "":
		return
	if Morality.base_delta(what) != 0.0:
		morality.act(what)
	heat.act(what)
	if r is Ragdoll:
		at = (r as Ragdoll).segment_position("torso_upper")
	acted.emit(what, at)


## A person saved (scenario rules decide what counts).
func saved(at: Vector3) -> void:
	_act("save", null, at)


## A building lost a piece. Heat per building is throttled; a building that
## loses most of itself counts as a collapse once.
func on_shattered(b: BenchBuilding, at: Vector3) -> void:
	var id := b.get_instance_id()
	var st: Dictionary = _buildings.get(id, {"t": -9.0, "collapsed": false})
	if _clock - float(st["t"]) > 2.0:
		st["t"] = _clock
		_act("property", null, at)
	if not st["collapsed"] and b.piece_count() > 0 and float(b.loose_count()) / float(b.piece_count() + b.loose_count()) > 0.35:
		st["collapsed"] = true
		_act("collapse", null, at)
	_buildings[id] = st


func _physics_process(dt: float) -> void:
	_clock += dt
	morality.tick(dt)
	heat.tick(dt)


func clear_heat() -> void:
	heat.clear()
