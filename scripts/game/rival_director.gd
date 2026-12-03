class_name RivalDirector
extends Node
## Sends the rival supers (M9) and lets you take their power.
## A rival comes when the alert has been high (`rival.from_stars`) and the
## last one was long enough ago (`rival.every_s`), or when an assignment
## calls one (Scenario: kind "rival"). It arrives out of sight 60-90 m away
## and comes at you. Beaten (dead), its body can be absorbed: stand over it
## and hold E (`rival.absorb_s`). The power becomes a permanent perk
## (Voyage.absorbed -> Augments.apply): the Paragon's makes you take less
## damage, Carrion's heals you faster and makes every harvest richer.
## They keep coming (owner, 2026-12-02: "I cannot see rivals anymore": with
## two kinds, absorbing both had ended them for good): a kind whose power
## you've taken returns a tier higher (Voyage.rival_beaten; tougher, faster,
## "Paragon II"); its perk stays, another absorb pays essence.
## F1 > Rivals > Send one now.

signal absorbed_power(kind: String)

const PERKS := {
	"paragon": "The Paragon's resolve: you take a quarter less damage.",
	"carrion": "Carrion's hunger: you heal twice as fast and every harvest pays half again.",
}

var active: Rival
const ATTACKS := ["grab", "haymaker", "combo", "lunge", "leap", "throw", "feint", "sonic", "meteor"]
var _cool := 0.0
var _absorb := 0.0
var _body: Ragdoll
var _body_kind := ""


func _ready() -> void:
	add_to_group("rival_director")
	_cool = Tuning.number("rival.first_after_s", 120.0)
	DebugHook.button(self, "Rivals", "Send one now", func() -> String:
		var r := send()
		return "%s comes for you" % r.title() if r else "No street to send it to")
	DebugHook.pick(self, "Rivals", "Next attack", ATTACKS, func(i: int) -> String:
		var r := send()
		if r == null:
			return "No rival available"
		r.force(ATTACKS[i])
		return "%s: %s next" % [r.title(), ATTACKS[i]])


func _voyage() -> Voyage:
	return Voyage.of(get_tree())


func available_kind() -> String:
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	return Rival.kind_for(cs.morality.value if cs else 0.0)


## How many times you've taken this kind's power: its next one's tier.
func tier_of(kind: String) -> int:
	var v := _voyage()
	return int(v.rival_beaten.get(kind, 0)) if v else 0


## A rival on its way, 60-90 m off on a street. Null if none can come.
func send() -> Rival:
	if is_instance_valid(active) and active.ragdoll.is_alive():
		return active
	var kind := available_kind()
	var pl := get_tree().get_first_node_in_group("player") as Node3D
	var city := get_tree().get_first_node_in_group("city") as City
	if kind == "" or pl == null:
		return null
	var at := Vector3.INF
	for i in 8:
		var a := randf() * TAU
		var p := pl.global_position + Vector3(cos(a), 0, sin(a)) * randf_range(60.0, 90.0)
		if city:
			p = city.nearest_street(p)
		if p != Vector3.INF:
			at = p
			break
	if at == Vector3.INF:
		var a2 := randf() * TAU
		at = pl.global_position + Vector3(cos(a2), 0, sin(a2)) * 30.0
		at.y = pl.global_position.y
	active = Rival.spawn_rival(city if city else get_parent(), at + Vector3.UP * 0.05, kind, tier_of(kind))
	active.defeated.connect(_on_defeated)
	_cool = Tuning.number("rival.every_s", 300.0)
	return active


func _on_defeated(r: Rival) -> void:
	_body = r.ragdoll
	_body_kind = r.rival_kind
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	if cs:
		cs.rival_defeated(r.ragdoll.segment_position("torso_upper"))
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud:
		hud.toast("%s IS DEAD\nStand over the body and hold E to take its power" % r.title(), 4.0)


func _physics_process(dt: float) -> void:
	var pl := get_tree().get_first_node_in_group("player") as Reaper
	if pl == null:
		return
	_absorb_step(dt, pl)
	if Voyage.is_aboard(get_tree()):
		return
	_cool -= dt
	var cs := get_tree().get_first_node_in_group("conscience") as Conscience
	var sc := get_tree().get_first_node_in_group("scenario") as Scenario
	if _cool <= 0.0 and cs and cs.heat.stars() >= int(Tuning.number("rival.from_stars", 3)) and not (sc and sc.running()):
		send()


## Can the player absorb now (standing over a beaten rival)?
func can_absorb(pl: Node3D) -> bool:
	if not is_instance_valid(_body) or _body_kind == "":
		return false
	return _body.segment_position("torso_upper").distance_to(pl.global_position) < Tuning.number("rival.absorb_m", 3.0)


func absorb_progress() -> float:
	return _absorb


func _absorb_step(dt: float, pl: Reaper) -> void:
	if not can_absorb(pl):
		_absorb = 0.0
		return
	if bool(pl.intent.get("use", false)) or bool(pl.intent.get("absorb", false)):
		_absorb += dt / maxf(Tuning.number("rival.absorb_s", 1.6), 0.1)
		pl.add_shake(0.006)
		if _absorb >= 1.0:
			_take(pl)
	else:
		_absorb = maxf(0.0, _absorb - dt)


func _take(pl: Reaper) -> void:
	var kind := _body_kind
	var at := _body.segment_position("torso_upper")
	_absorb = 0.0
	_body_kind = ""
	var v := _voyage()
	if v:
		if not v.absorbed.has(kind):
			v.absorbed.append(kind)
		v.rival_beaten[kind] = int(v.rival_beaten.get(kind, 0)) + 1
		v.essence += int(Tuning.number("rival.essence", 300))
		v.save()
		v.apply_augments()
	# The power leaves the body: it burns away to a husk.
	_body.take_hit("torso_upper", 20000.0, false, at, Vector3.UP, Vector3.UP * 50.0)
	var flash := Beam.make(_body.get_parent(), at + Vector3.DOWN * 1.0, 30.0, 1.0, Rival.KINDS[kind]["glow"], 1.0)
	flash.target = 2.5
	flash.life = 1.5
	pl.add_shake(0.2)
	Sfx.at(self, "impact_heavy", at, {"pitch": 0.5, "volume_db": 4.0})
	var hud := get_tree().get_first_node_in_group("hud") as Hud
	if hud:
		hud.toast("POWER ABSORBED\n" + str(PERKS.get(kind, "")), 5.0)
	var h := get_tree().get_first_node_in_group("handler") as Handler
	if h:
		h.say("absorb", true)
	absorbed_power.emit(kind)
