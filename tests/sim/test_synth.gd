extends TestCase
## Synthesised alien-tech sounds: in level (no clipping, not silent), loops
## seamless at the join, and quick enough to build at boot.


func _stats(w: AudioStreamWAV) -> Dictionary:
	var d := w.data
	var n := d.size() / 2
	var peak := 0
	var sum := 0.0
	for i in n:
		var v := d.decode_s16(i * 2)
		peak = maxi(peak, absi(v))
		sum += float(v) * float(v)
	var first := d.decode_s16(0)
	var last := d.decode_s16((n - 1) * 2)
	return {"peak": peak, "rms": sqrt(sum / n), "join": absi(first - last), "n": n}


func test_sounds_in_level_and_seamless() -> void:
	var t0 := Time.get_ticks_msec()
	var hum := Synth.hum()
	var beam := Synth.beam()
	var sweep := Synth.sweep()
	var ms := Time.get_ticks_msec() - t0
	note("built in %d ms" % ms)
	check(ms < 3000, "quick to build (%d ms)" % ms)
	for pair: Array in [["hum", hum, true], ["beam", beam, true], ["sweep", sweep, false]]:
		var s := _stats(pair[1])
		note("%s: peak %d rms %.0f join %d" % [pair[0], s["peak"], s["rms"], s["join"]])
		check(int(s["peak"]) < 32000 and float(s["rms"]) > 1500.0, "%s in level" % pair[0])
		if pair[2]:
			check(int(s["join"]) < 2500, "%s loops without a click (step %d)" % [pair[0], s["join"]])
	check(Synth.beam() == beam, "cached")


func test_rain_and_rotor_in_level() -> void:
	for pair: Array in [["rain", Synth.rain()], ["rotor", Synth.rotor()]]:
		var s := _stats(pair[1])
		note("%s: peak %d rms %.0f" % [pair[0], s["peak"], s["rms"]])
		check(int(s["peak"]) < 32000 and float(s["rms"]) > 800.0, "%s in level" % pair[0])
