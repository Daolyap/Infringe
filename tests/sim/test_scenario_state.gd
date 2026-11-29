extends TestCase
## Scenario rules: seeded targets, scoring, ends and ranks.


func test_seed_sets_targets() -> void:
	var a := ScenarioState.new("takedown", 77)
	var b := ScenarioState.new("takedown", 77)
	check(a.targets == b.targets, "same seed, same gang size")
	check(a.targets >= 5 and a.targets <= 8, "within the range (%d)" % a.targets)
	check(ScenarioState.ids().has("rampage") and ScenarioState.ids().has("takedown"), "both scenarios listed")


func test_rampage_scores_and_ranks_on_time_out() -> void:
	var s := ScenarioState.new("rampage", 1)
	for i in 40:
		s.note("innocent_kill")
	s.note("collapse")
	check(s.score == 4600, "score %d" % s.score)
	s.tick(10.0)
	check(s.running(), "still running")
	s.tick(1000.0)
	check(s.state == "over", "time out ends it")
	check(s.rank() == "B", "rank %s" % s.rank())
	check(s.note("innocent_kill") == 0, "nothing scores after the end")


func test_takedown_wins_early_and_punishes_innocents() -> void:
	var clean := ScenarioState.new("takedown", 5)
	var messy := ScenarioState.new("takedown", 5)
	for s: ScenarioState in [clean, messy]:
		s.tick(60.0)
		for i in s.targets:
			s.note("guilty_kill")
	check(clean.state == "won", "all targets down: won")
	for i in 3:
		messy.note("innocent_kill")  # after the end: ignored
	var m2 := ScenarioState.new("takedown", 5)
	for i in 3:
		m2.note("innocent_kill")
	m2.tick(60.0)
	for i in m2.targets:
		m2.note("guilty_kill")
	note("clean %d (%s), with 3 innocents %d (%s)" % [clean.score, clean.rank(), m2.score, m2.rank()])
	check(m2.score < clean.score - 1000, "innocents cost")
	check(clean.rank() < m2.rank() or clean.rank() == "S", "clean ranks higher")


func test_takedown_fails_on_time_out_or_down() -> void:
	var s := ScenarioState.new("takedown", 5)
	s.tick(1000.0)
	check(s.state == "failed" and s.rank() == "F", "time out fails")
	var d := ScenarioState.new("takedown", 5)
	d.player_down()
	check(d.state == "failed", "going down fails")
	var r := ScenarioState.new("rampage", 5)
	r.note("police_kill")
	r.player_down()
	check(r.state == "over" and r.score == 150, "a rampage just ends, score kept")
