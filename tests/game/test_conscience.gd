extends TestCase
## Deaths move the meters: an innocent corrupts and heats, an untagged bench
## body counts for nothing, and the felt cue flips with corruption.


func _floor(w: Node3D) -> void:
	var f := StaticBody3D.new()
	var cs := CollisionShape3D.new()
	var box := BoxShape3D.new()
	box.size = Vector3(100, 0.2, 100)
	cs.shape = box
	f.add_child(cs)
	f.position = Vector3(0, -0.1, 0)
	w.add_child(f)


func test_innocent_death_corrupts_and_heats() -> void:
	Tuning.reload()
	var w := world()
	_floor(w)
	var cs := Conscience.new()
	w.add_child(cs)
	var desens := Desensitisation.new()
	w.add_child(desens)
	await ticks(2)
	var felt: Array[float] = []
	cs.innocent_died.connect(func(f: float, _a: Vector3) -> void: felt.append(f))
	var c := Civilian.spawn(w, Ragdoll.CIVILIANS[0], Transform3D.IDENTITY)
	var bench := Ragdoll.spawn(w, Ragdoll.CIVILIANS[1], Transform3D(Basis(), Vector3(4, 0, 0)))
	await ticks(20)
	bench.take_hit("head", 12000.0, true, bench.segment_position("head"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	near(cs.morality.value, 0.0, 0.001, "untagged body: no corruption")
	Conscience.blame(c.ragdoll)
	c.ragdoll.take_hit("head", 12000.0, true, c.ragdoll.segment_position("head"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	check(cs.morality.value >= Morality.base_delta("innocent_kill") - 0.01, "innocent kill corrupts (%.2f)" % cs.morality.value)
	check(cs.heat.value > 0.0, "and draws heat, if little with nobody watching (%.2f)" % cs.heat.value)
	check(felt.size() == 1 and felt[0] < -0.9, "a clean Reaper feels it as wrong (%s)" % str(felt))
	var early := desens.drain()
	await ticks(30)
	check(early < desens.drain(), "the drain eases in (%.2f -> %.2f)" % [early, desens.drain()])
	check(desens.drain() > 0.6, "the screen drains (%.2f)" % desens.drain())
	await ticks(20)
	check(desens.drain() > 0.6, "and holds a moment (%.2f)" % desens.drain())
	# Corrupt: the next one lands as a reward.
	cs.morality.value = 90.0
	var c2 := Civilian.spawn(w, Ragdoll.CIVILIANS[2], Transform3D(Basis(), Vector3(-4, 0, 0)))
	await ticks(20)
	Conscience.blame(c2.ragdoll)
	c2.ragdoll.take_hit("head", 12000.0, true, c2.ragdoll.segment_position("head"), Vector3.BACK, Vector3.ZERO)
	await ticks(20)
	check(felt.size() == 2 and felt[1] > 0.9, "a corrupt Reaper feels it as a reward (%s)" % str(felt))
	check(desens.warmth() > 0.3, "the screen warms (%.2f)" % desens.warmth())
	Engine.time_scale = 1.0


func test_mutilating_the_dead_counts_a_little() -> void:
	Tuning.reload()
	var w := world()
	_floor(w)
	var cs := Conscience.new()
	w.add_child(cs)
	await ticks(2)
	var c := Civilian.spawn(w, Ragdoll.CIVILIANS[3], Transform3D.IDENTITY)
	await ticks(10)
	Conscience.blame(c.ragdoll)
	c.ragdoll.kill()
	await ticks(30)
	var before := cs.morality.value
	c.ragdoll.burst_segment("upperarm_l", c.ragdoll.segment_position("upperarm_l"), Vector3.LEFT, 8000.0)
	await ticks(3)
	check(cs.morality.value > before, "desecration corrupts (%.2f -> %.2f)" % [before, cs.morality.value])


func test_deaths_you_did_not_cause_do_not_count() -> void:
	Tuning.reload()
	var w := world()
	_floor(w)
	var cs := Conscience.new()
	w.add_child(cs)
	await ticks(2)
	var a := Civilian.spawn(w, Ragdoll.CIVILIANS[0], Transform3D.IDENTITY)
	var b := Civilian.spawn(w, Ragdoll.CIVILIANS[1], Transform3D(Basis(), Vector3(20, 0, 0)))
	await ticks(10)
	a.ragdoll.kill()
	await ticks(3)
	near(cs.morality.value, 0.0, 0.001, "a death nobody caused")
	cs.violence(Vector3(20, 0, 0), 5.0, 3.0)
	b.ragdoll.kill()
	await ticks(3)
	check(cs.morality.value > 0.0, "a death in the Reaper's violence counts (%.1f)" % cs.morality.value)


func test_corruption_round_trips_through_the_profile() -> void:
	var m := Morality.new()
	m.act("innocent_kill", 5.0)
	var prof := {"morality": m.to_dict()}
	var n := Morality.new()
	n.from_dict(JSON.parse_string(JSON.stringify(prof))["morality"])
	near(n.value, m.value, 0.001, "corruption restored")
	check(not Profile.enabled, "tests never write the profile")


## The alert rises with who saw it: a kill nobody sees barely registers; the
## same kill in front of people raises it several times as much.
func test_witnesses_raise_the_alert() -> void:
	Tuning.reload()
	var w := world()
	_floor(w)
	var cs := Conscience.new()
	w.add_child(cs)
	await ticks(2)
	var lone := Civilian.spawn(w, Ragdoll.CIVILIANS[0], Transform3D(Basis(), Vector3(0, 0, 0)))
	await ticks(10)
	Conscience.blame(lone.ragdoll)
	lone.ragdoll.take_hit("head", 12000.0, true, lone.ragdoll.segment_position("head"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	var unseen := cs.heat.value
	cs.heat.clear()
	var victim := Civilian.spawn(w, Ragdoll.CIVILIANS[1], Transform3D(Basis(), Vector3(60, 0, 0)))
	for i in 3:
		Civilian.spawn(w, Ragdoll.CIVILIANS[i], Transform3D(Basis(), Vector3(60 + 3 + i * 2, 0, 4)))
	await ticks(10)
	Conscience.blame(victim.ragdoll)
	victim.ragdoll.take_hit("head", 12000.0, true, victim.ragdoll.segment_position("head"), Vector3.BACK, Vector3.ZERO)
	await ticks(5)
	note("unseen %.3f, seen by three %.3f" % [unseen, cs.heat.value])
	check(unseen > 0.0 and cs.heat.value > unseen * 3.0, "witnesses raise the alert")
