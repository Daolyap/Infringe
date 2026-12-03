extends TestCase
## Powers 7-10 and time bend (owner, 2026-12-02): fire sets people alight
## (they char and die), radiation sickens and kills, poison chokes and leaves
## a cloud, mind control turns a civilian on a bystander, time bend slows the
## world and gives you your speed back.


func _main() -> Array:
	Tuning.reload()
	Profile.enabled = false
	Engine.time_scale = 1.0
	OS.set_environment("INF_RANGE", "1")
	var main: Main = load("res://scenes/main.tscn").instantiate()
	world().add_child(main)
	await ticks(3)
	var pad := (main.world as TestRange).get_node("GorePad") as GorePad
	return [main, pad]


func _person(pad: GorePad, at: Vector3) -> Ragdoll:
	var who := pad.spawn_person(Transform3D(Basis(), at))
	who.set_meta("role", "civilian")
	return who


## Stand 5 m behind `at`, looking at it, using `power`, LMB held for `hold_ticks`.
func _use(main: Main, at: Vector3, power: String, hold_ticks: int) -> void:
	var r := main.player
	r.global_position = at + Vector3(0, 0, 5)
	r.rotation.y = 0.0
	r.head.rotation.x = deg_to_rad(-12.0)
	r.power = power
	var it := {"primary": true}
	r.intent_source = func() -> Dictionary: return it
	await ticks(hold_ticks)
	it["primary"] = false


func test_fire_sets_people_alight() -> void:
	var s: Array = await _main()
	var main: Main = s[0]
	var at := TestRange.GORE_PAD + Vector3(0, 0.1, -6)
	var who := _person(s[1], at)
	await ticks(10)
	await _use(main, at, "fire", 60)
	var b := main.get_node("Burning") as Burning
	check(b.is_burning(who), "on fire")
	await ticks(60 * 8)
	check(not who.is_alive(), "burnt to death")
	check(who.condition.y > 0.4, "the skin charred (%.2f)" % who.condition.y)
	check(int(main.conscience.morality.counts.get("innocent_kill", 0)) == 1, "on you")


func test_radiation_and_poison_linger() -> void:
	var s: Array = await _main()
	var main: Main = s[0]
	var at := TestRange.GORE_PAD + Vector3(-4, 0.1, -6)
	var who := _person(s[1], at)
	await ticks(10)
	await _use(main, at, "radiation", 120)
	var a := main.get_node("Afflictions") as Afflictions
	var rad := a.dose_of(who, "rad")
	check(rad > 0.5, "a dose of radiation (%.2f)" % rad)
	await ticks(60 * 6)
	check(who.condition.z > 0.3, "sickly skin (%.2f)" % who.condition.z)
	check(not who.is_alive(), "a lethal dose keeps killing after you stop")
	# Poison: a dose, and a cloud left behind that keeps dosing.
	var at2 := TestRange.GORE_PAD + Vector3(4, 0.1, -6)
	var who2 := _person(s[1], at2)
	await ticks(10)
	await _use(main, at2, "poison", 90)
	check(a.dose_of(who2, "poison") > 0.3 or not who2.is_alive(), "poisoned (%.2f)" % a.dose_of(who2, "poison"))
	check(not a._clouds.is_empty(), "a cloud hangs where it landed")
	var late := _person(s[1], at2 + Vector3(0.5, 0, 0))
	await ticks(60 * 3)
	check(a.dose_of(late, "poison") > 0.0 or not late.is_alive(), "walking into the cloud poisons too")


func test_mind_control_turns_one_on_another() -> void:
	var s: Array = await _main()
	var main: Main = s[0]
	var pad: GorePad = s[1]
	var at := TestRange.GORE_PAD + Vector3(0, 0.1, -6)
	var thrall_body := Ragdoll.spawn(pad, Ragdoll.CIVILIANS[0], Transform3D(Basis(), at), {"role": "civilian"})
	var civ := Civilian.new()
	civ.ragdoll = thrall_body
	thrall_body.add_child(civ)
	var victim := _person(pad, at + Vector3(2.5, 0, 0))
	await ticks(20)
	var mc := main.player.get_node("MindControl") as MindControl
	check(mc.enthral(thrall_body), "taken")
	check(mc.is_thrall(thrall_body), "a thrall now")
	var hp0 := victim.damage.total
	for i in 60 * 6:
		await ticks(1)
		if not victim.is_alive() or victim.damage.total > hp0 + 2000.0:
			break
	check(victim.damage.total > hp0 or not victim.is_alive(), "the thrall beat the bystander (%.0f J taken)" % (victim.damage.total - hp0))


func test_time_bend_slows_the_world_not_you() -> void:
	var s: Array = await _main()
	var main: Main = s[0]
	var tb := main.player.get_node("TimeBend") as TimeBend
	tb.toggle()
	check(tb.on, "on")
	check(Engine.time_scale < 0.5, "the world slows (%.2f)" % Engine.time_scale)
	check(main.player.time_k > 2.0, "you keep your speed (x%.1f)" % main.player.time_k)
	tb.toggle()
	check(not tb.on and is_equal_approx(Engine.time_scale, 1.0), "and back")
	check(Engine.physics_ticks_per_second == 60, "the physics rate restored")
	check(main.player.time_k == 1.0, "your speed back to normal")
