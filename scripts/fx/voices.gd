class_name Voices
extends Node
## People make sound (owner: "screams, agony" missing). Listens to every body
## (registration group "voices"): a cry when hurt, a death sound (not from a
## body whose head is gone), heavy thuds when a thrown body hits something.
## Screams of panic come from Civilian itself. Voice by body: civ_f_* female.
## Pools of CC0 candidates, a different one each time (data/sfx.json "pool").

var _last := {}  # ragdoll id -> last pain time (ms)


func _ready() -> void:
	add_to_group("voices")


static func gender(r: Ragdoll) -> String:
	return "f" if r.variant.begins_with("civ_f") else "m"


static func has_head(r: Ragdoll) -> bool:
	return r.bodies.has("head") and not r.damage.destroyed.has("head") and not r.damage.severed.has("head")


func register(r: Ragdoll) -> void:
	r.hit_taken.connect(func(_s: String, e: float, _p: Vector3, _d: Vector3) -> void:
		if not is_instance_valid(r) or not r.is_alive() or e < 60.0 or not has_head(r):
			return
		var id := r.get_instance_id()
		var now := Time.get_ticks_msec()
		if now - int(_last.get(id, -10000)) < 700:
			return
		_last[id] = now
		Sfx.at(r, "pain_" + gender(r), r.segment_position("head")))
	r.died.connect(func() -> void:
		# Next frame: a burst that killed them has removed the head by then.
		# A weak reference: the body may be gone by then (frozen into a
		# statue, taken up the beam), and a freed lambda capture errors.
		var wr: WeakRef = weakref(r)
		get_tree().process_frame.connect(func() -> void:
			var rr := wr.get_ref() as Ragdoll
			if rr and has_head(rr):
				Sfx.at(rr, "death_" + gender(rr), rr.segment_position("head")), CONNECT_ONE_SHOT))
	r.impacted.connect(func(_s: String, e: float, p: Vector3, _n: Vector3, _sp: float) -> void:
		if e > Tuning.number("gore.impact_sound_j", 1500.0):
			Sfx.at(r, "impact_heavy", p, {"volume_db": clampf((e - 1500.0) / 4000.0, 0.0, 6.0)}))


## A hurt, limping person moans now and then (Civilian calls this).
static func moan(r: Ragdoll) -> void:
	if is_instance_valid(r) and r.is_alive() and has_head(r):
		Sfx.at(r, "pain_" + gender(r), r.segment_position("head"), {"volume_db": -6.0, "pitch": 0.9})


static func scream(r: Ragdoll) -> void:
	if is_instance_valid(r) and r.is_alive() and has_head(r):
		Sfx.at(r, "scream_" + gender(r), r.segment_position("head"))
