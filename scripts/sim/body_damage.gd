class_name BodyDamage
extends RefCounted
## Per-segment damage for one body (DESIGN §6.1): energy taken, bone broken,
## severed. Thresholds scale with segment mass, so the same rule works for a
## light Clerk's hand and a Butcher's thigh. Emits events for presentation.

## Energy (J) to break the segment's bone, per sqrt(kg) of segment mass.
const BREAK_J_PER_SQRT_KG := 120.0
## Accumulated energy (J) to sever the segment from its parent, per sqrt(kg).
const SEVER_J_PER_SQRT_KG := 420.0
## A single hit of this many J per sqrt(kg) destroys the segment outright
## (head ~6.7 kJ, chest ~13 kJ): superpowers burst bodies, they don't only cut.
const BURST_J_PER_SQRT_KG := 3000.0
## Blood volume (litres) and how much each joule of wound bleeds out (vitals lose more).
const BLOOD_L := 5.0
const VITAL := {"head": 6.0, "torso_upper": 2.5, "torso_lower": 1.5}
## Body dies when total damage passes this (J), or the head is destroyed or severed.
const LETHAL_J := 900.0
const HEAD_LETHAL_J := 260.0
## One hit on a limb counts at most this share of lethal: losing an arm or a
## leg leaves someone down and dying (Ragdoll.dying), not dead on the spot
## (owner: "people are either dead or alive"). Vitals count in full.
const LIMB_LETHAL_CAP := 0.6

var plan: BodyPlan
var taken: Dictionary = {}   ## seg -> J
var broken: Dictionary = {}  ## seg -> true
var severed: Dictionary = {} ## seg -> true (cut from its parent)
var destroyed: Dictionary = {} ## seg -> true (burst: nothing left of it)
var alive := true
var total := 0.0
## Bosses and brutes: multiplies every threshold (break, sever, lethal).
var toughness := 1.0


func _init(p_plan: BodyPlan) -> void:
	plan = p_plan
	for s in plan.order:
		taken[s] = 0.0


func break_threshold(seg: String) -> float:
	return BREAK_J_PER_SQRT_KG * sqrt(plan.segment_mass(seg)) * toughness


func sever_threshold(seg: String) -> float:
	return SEVER_J_PER_SQRT_KG * sqrt(plan.segment_mass(seg)) * toughness


func burst_threshold(seg: String) -> float:
	return BURST_J_PER_SQRT_KG * sqrt(plan.segment_mass(seg)) * toughness


func lethal() -> float:
	return LETHAL_J * toughness


## Apply `energy` joules to `seg`. Returns a list of events:
## {"type": "break"|"sever"|"burst"|"death", "segment": seg}
func apply(seg: String, energy: float, hits_bone: bool) -> Array[Dictionary]:
	var ev: Array[Dictionary] = []
	if energy <= 0.0 or not taken.has(seg):
		return ev
	taken[seg] = float(taken[seg]) + energy
	if VITAL.has(seg):
		total += energy * float(VITAL[seg])
	else:
		total += minf(energy, lethal() * LIMB_LETHAL_CAP)
	if hits_bone and not broken.has(seg) and energy >= break_threshold(seg):
		broken[seg] = true
		ev.append({"type": "break", "segment": seg})
	# One overwhelming blow destroys the segment (it bursts) instead of cutting it.
	if not destroyed.has(seg) and energy >= burst_threshold(seg):
		destroyed[seg] = true
		broken[seg] = true
		if plan.parent_of(seg) != "":
			severed[seg] = true
		ev.append({"type": "burst", "segment": seg})
	# The torso_lower is the root; it can't be cut from anything.
	elif plan.parent_of(seg) != "" and not severed.has(seg) and float(taken[seg]) >= sever_threshold(seg):
		severed[seg] = true
		broken[seg] = true
		ev.append({"type": "sever", "segment": seg})
	var vital_gone := destroyed.has("head") or destroyed.has("torso_upper") or destroyed.has("torso_lower")
	if alive and (vital_gone or total >= lethal() or (seg == "head" and (float(taken[seg]) >= HEAD_LETHAL_J * toughness or severed.has("head")))):
		alive = false
		ev.append({"type": "death", "segment": seg})
	return ev


func kill() -> void:
	alive = false
