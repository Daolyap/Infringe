extends TestCase
## The ship as a place (ShipDecks): a door behind the beam pad opens onto a
## corridor; the lab, the crew hold, the hangar gallery, the reliquary and
## the drive core lie off it; you can walk there, you can't fall into the
## core's shaft, and the crew walk the decks.


func _ship() -> Mothership:
	var w := world()
	var ship := Mothership.new()
	w.add_child(ship)
	return ship


func _ray(ship: Mothership, a: Vector3, b: Vector3) -> Dictionary:
	var q := PhysicsRayQueryParameters3D.create(ship.at(a), ship.at(b), 1)
	return ship.get_world_3d().direct_space_state.intersect_ray(q)


func test_the_decks_are_open_and_floored() -> void:
	var ship := _ship()
	await ticks(3)
	check(ship.decks != null, "the ship has decks")
	check(_ray(ship, Vector3(0, 1.2, 5.0), Vector3(0, 1.2, ShipDecks.Z1 - 1.0)).is_empty(), "the bridge door and the corridor are open")
	for c: Vector3 in [ShipDecks.LAB, ShipDecks.HOLD, ShipDecks.GALLERY, ShipDecks.RELIQUARY]:
		var inside := Vector3(signf(c.x) * 4.5, 1.2, c.z)
		check(_ray(ship, Vector3(0, 1.2, c.z), inside).is_empty(), "through the door at z %.0f" % c.z)
		var down := _ray(ship, inside + Vector3.UP, inside + Vector3.DOWN * 3.0)
		check(not down.is_empty() and absf((down["position"] as Vector3).y - ship.at(Vector3.ZERO).y) < 0.05, "a floor in the room at z %.0f" % c.z)
	var down2 := _ray(ship, Vector3(0, 1.2, ShipDecks.CORE.z - 6.5), Vector3(0, -2.0, ShipDecks.CORE.z - 6.5))
	check(not down2.is_empty(), "the core's catwalk has a floor")
	var fence := _ray(ship, Vector3(0, 2.0, ShipDecks.CORE.z - 7.0), ShipDecks.CORE + Vector3(0, 2.0, 0))
	check(not fence.is_empty() and ship.to_local(fence["position"]).distance_to(ShipDecks.CORE + Vector3(0, 2.0, 0)) > ShipDecks.PIT_R - 0.3,
		"a fence round the shaft (you can't jump in)")
	check(ship.decks.room_at(ShipDecks.LAB + Vector3(-1, 1, 0)) == "lab" and ship.decks.room_at(Vector3(0, 1, 30)) == "corridor"
		and ship.decks.room_at(ShipDecks.CORE + Vector3(6, 0.5, 0)) == "core", "rooms are known by place")


func test_you_can_walk_from_the_bridge_into_the_lab() -> void:
	var ship := _ship()
	var it := {"move": Vector2(0, 1)}
	var r := Reaper.new()
	r.intent_source = func() -> Dictionary: return it
	ship.get_parent().add_child(r)
	r.restrained = true  # as aboard: walking only
	r.global_transform = Transform3D(Basis(Vector3.UP, PI), ship.at(Vector3(0, 0.2, 11.5)))  # facing +Z, behind the pad
	for i in 600:
		await ticks(1)
		if ship.to_local(r.global_position).z > ShipDecks.LAB.z:
			break
	var p := ship.to_local(r.global_position)
	check(p.z > ShipDecks.LAB.z - 0.5 and absf(p.x) < ShipDecks.CW * 0.5, "down the corridor (%s)" % str(p))
	r.global_transform = Transform3D(Basis(Vector3.UP, PI * 0.5), r.global_position)  # face -X, the lab door
	for i in 400:
		await ticks(1)
		if ship.to_local(r.global_position).x < ShipDecks.LAB.x + 2.0:
			break
	p = ship.to_local(r.global_position)
	check(ship.decks.room_at(p + Vector3.UP) == "lab", "into the lab (%s)" % str(p))
	check(p.y > -0.3, "on the floor, not through it")


func test_the_crew_walk_the_decks() -> void:
	var ship := _ship()
	await ticks(2)
	var a := ship.decks.get_node("DeckAttendant0") as Node3D
	var start := a.position
	var moved := 0.0
	for i in 900:
		await ticks(1)
		moved = maxf(moved, a.position.distance_to(start))
	check(moved > 3.0, "an attendant walked somewhere (%.1f m)" % moved)
