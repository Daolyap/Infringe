extends TestCase
## Same seed, same sequence; forks are independent of the parent's use.


func test_same_seed_same_sequence() -> void:
	var a := GameRng.new(42)
	var b := GameRng.new(42)
	for i in 50:
		check(a.randi_range(0, 1000) == b.randi_range(0, 1000), "draw %d matches" % i)


func test_fork_is_stable() -> void:
	var a := GameRng.new(7)
	var fa := a.fork("chunk:3,4").randf()
	var b := GameRng.new(7)
	b.randf()
	b.randf()
	check(is_equal_approx(fa, b.fork("chunk:3,4").randf()), "fork ignores parent draws")


func test_state_round_trip() -> void:
	var a := GameRng.new(99)
	a.randf()
	var st := a.get_state()
	var x := a.randf()
	var b := GameRng.new(1)
	b.set_state(JSON.parse_string(JSON.stringify(st)))
	check(is_equal_approx(x, b.randf()), "resumed from JSON state")
