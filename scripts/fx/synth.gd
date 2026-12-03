class_name Synth
extends RefCounted
## Alien-tech sounds rendered in code (no asset to license; the harvesters'
## machines shouldn't sound like anything recorded on Earth). Each is built
## once and cached. Loops are seamless: every partial, tremolo and vibrato
## completes whole cycles in the loop's length.
##   hum()    the ship's bridge: low harmonics with a slow beat, a little air
##   beam()   the beam: a buzzing column (saw-like, tremolo) with a glassy
##            shimmer drifting on top
##   sweep()  a one-shot transport: a falling, then rising, filtered whoosh

const RATE := 22050

static var _cache: Dictionary = {}


static func hum() -> AudioStreamWAV:
	if not _cache.has("hum"):
		_cache["hum"] = _render(4.0, true, func(t: float, st: Dictionary) -> float:
			var v := 0.42 * sin(TAU * 41.25 * t) + 0.22 * sin(TAU * 82.5 * t + 0.4) + 0.1 * sin(TAU * 123.75 * t + 1.1) \
					+ 0.05 * sin(TAU * 247.5 * t)
			v *= 0.8 + 0.2 * sin(TAU * 0.25 * t)
			st["lp"] = float(st.get("lp", 0.0)) + (float(st["n"]) - float(st.get("lp", 0.0))) * 0.02
			return (v + float(st["lp"]) * 0.5) * 0.55)
	return _cache["hum"]


static func beam() -> AudioStreamWAV:
	if not _cache.has("beam"):
		_cache["beam"] = _render(4.0, true, func(t: float, st: Dictionary) -> float:
			# A band-limited saw at 110 Hz (harmonics 1/n), buzzing at 8 Hz.
			var saw := 0.0
			for n in range(1, 9):
				saw += sin(TAU * 110.0 * n * t) / n
			saw *= 0.32 * (0.7 + 0.3 * sin(TAU * 8.0 * t))
			# A sub an octave down.
			var sub := 0.3 * sin(TAU * 55.0 * t)
			# Glassy shimmer: 1760 Hz with a slow vibrato (periodic phase).
			var ph := TAU * (1760.0 * t + 6.0 / TAU * sin(TAU * 0.5 * t))
			var shimmer := 0.07 * sin(ph) * (0.6 + 0.4 * sin(TAU * 0.75 * t))
			st["lp"] = float(st.get("lp", 0.0)) + (float(st["n"]) - float(st.get("lp", 0.0))) * 0.15
			return (saw + sub + shimmer + float(st["lp"]) * 0.18) * 0.6)
	return _cache["beam"]


## A helicopter: blade slap at 5 Hz (each a short burst of low noise and a
## thump), turbine whine above, all in a 4 s loop.
static func rotor() -> AudioStreamWAV:
	if not _cache.has("rotor"):
		_cache["rotor"] = _render(4.0, true, func(t: float, st: Dictionary) -> float:
			var ph := fmod(t * 5.0, 1.0)
			var slap := exp(-ph * 9.0)
			st["lp"] = float(st.get("lp", 0.0)) + (float(st["n"]) - float(st.get("lp", 0.0))) * 0.08
			var thump := sin(TAU * 60.0 * t) * slap * 0.5
			var whine := 0.05 * sin(TAU * 1250.0 * t) + 0.03 * sin(TAU * 2500.0 * t)
			return (float(st["lp"]) * (0.25 + slap * 1.6) + thump + whine) * 0.7)
	return _cache["rotor"]


## Rain: a bed of soft hiss (two filtered noises) with random droplet ticks.
static func rain() -> AudioStreamWAV:
	if not _cache.has("rain"):
		_cache["rain"] = _render(5.0, true, func(t: float, st: Dictionary) -> float:
			var n := float(st["n"])
			st["a"] = float(st.get("a", 0.0)) + (n - float(st.get("a", 0.0))) * 0.35
			st["b"] = float(st.get("b", 0.0)) + (n - float(st.get("b", 0.0))) * 0.05
			# Droplets: a sparse decaying tick when the noise peaks.
			st["d"] = float(st.get("d", 0.0)) * 0.992
			if n > 0.9994:
				st["d"] = 1.0
			var tick := float(st["d"]) * sin(t * 21000.0) * 0.4
			var swell := 0.85 + 0.15 * sin(TAU * 0.2 * t)
			return (float(st["a"]) * 0.35 + float(st["b"]) * 0.9 + tick) * swell * 0.8)
	return _cache["rain"]


## An explosion: a sharp crack into a long, low, rolling rumble.
static func boom() -> AudioStreamWAV:
	if not _cache.has("boom"):
		_cache["boom"] = _render(3.0, false, func(t: float, st: Dictionary) -> float:
			var n := float(st["n"])
			st["a"] = float(st.get("a", 0.0)) + (n - float(st.get("a", 0.0))) * 0.5
			st["b"] = float(st.get("b", 0.0)) + (n - float(st.get("b", 0.0))) * 0.012
			var crack := float(st["a"]) * exp(-t * 30.0)
			var rumble := float(st["b"]) * 6.0 * exp(-t * 1.3) * (0.7 + 0.3 * sin(TAU * 3.0 * t))
			var thump := sin(TAU * 38.0 * t * (1.0 - t * 0.15)) * exp(-t * 4.0) * 0.6
			return clampf((crack + rumble + thump) * 0.9, -1.0, 1.0))
	return _cache["boom"]


## Heat vision: a searing high buzz with a crackle (2 s loop).
static func laser() -> AudioStreamWAV:
	if not _cache.has("laser"):
		_cache["laser"] = _render(2.0, true, func(t: float, st: Dictionary) -> float:
			var buzz := 0.0
			for n in range(1, 7):
				buzz += sin(TAU * 220.0 * n * t) / n
			buzz *= 0.22 * (0.8 + 0.2 * sin(TAU * 30.0 * t))
			var whine := 0.12 * sin(TAU * 1760.0 * t + 2.0 * sin(TAU * 6.0 * t))
			st["c"] = float(st.get("c", 0.0)) * 0.97
			if float(st["n"]) > 0.996:
				st["c"] = 1.0
			var crackle := float(st["c"]) * float(st["n"]) * 0.5
			return (buzz + whine + crackle) * 0.7)
	return _cache["laser"]


static func sweep() -> AudioStreamWAV:
	if not _cache.has("sweep"):
		_cache["sweep"] = _render(1.6, false, func(t: float, st: Dictionary) -> float:
			var k := t / 1.6
			# Pitch falls then rises; the phase integrates the moving frequency.
			var f := lerpf(900.0, 140.0, smoothstep(0.0, 0.55, k)) + 600.0 * smoothstep(0.55, 1.0, k)
			st["ph"] = float(st.get("ph", 0.0)) + TAU * f / RATE
			var tone := sin(float(st["ph"])) * 0.35 + sin(float(st["ph"]) * 2.01) * 0.12
			var cut := lerpf(0.05, 0.4, sin(PI * k))
			st["lp"] = float(st.get("lp", 0.0)) + (float(st["n"]) - float(st.get("lp", 0.0))) * cut
			var env := smoothstep(0.0, 0.08, k) * smoothstep(1.0, 0.7, k)
			return (tone + float(st["lp"]) * 0.6) * env * 0.8)
	return _cache["sweep"]


## Render `seconds` of mono 16-bit sound from `fn(t, state) -> -1..1`.
## A pub-rock loop for street concerts (EventDirector "concert"): 8 s at
## 120 bpm, four-on-the-floor kick, snare on 2 and 4, eighth hats, a root-
## fifth bass that walks I-IV-V-I.
static func gig() -> AudioStreamWAV:
	if not _cache.has("gig"):
		_cache["gig"] = _render(8.0, true, func(t: float, st: Dictionary) -> float:
			var beat := t / 0.5
			var bt := fmod(t, 0.5)
			var kick := sin(TAU * (55.0 + 90.0 * exp(-bt * 30.0)) * bt) * exp(-bt * 9.0)
			var bar_beat := int(beat) % 4
			var snare := 0.0
			if bar_beat == 1 or bar_beat == 3:
				snare = float(st["n"]) * exp(-bt * 18.0) * 0.6 + sin(TAU * 190.0 * bt) * exp(-bt * 25.0) * 0.3
			var ht := fmod(t, 0.25)
			var hat := float(st["n"]) * exp(-ht * 60.0) * 0.18
			var roots := [55.0, 73.4, 82.4, 55.0]
			var root: float = roots[int(t / 2.0) % 4]
			var note := root * (1.5 if int(beat * 2.0) % 4 == 3 else 1.0)
			var bass := (fmod(t * note, 1.0) * 2.0 - 1.0) * 0.22 * (0.6 + 0.4 * exp(-fmod(t, 0.25) * 8.0))
			var gtr := signf(sin(TAU * note * 2.0 * t)) * 0.07 * (1.0 if int(beat) % 2 == 0 else 0.6)
			return clampf((kick * 0.8 + snare + hat + bass + gtr) * 0.8, -1.0, 1.0))
	return _cache["gig"]


static func _render(seconds: float, loop: bool, fn: Callable) -> AudioStreamWAV:
	var rng := RandomNumberGenerator.new()
	rng.seed = 1234
	var n := int(RATE * seconds)
	var data := PackedByteArray()
	data.resize(n * 2)
	var st := {}
	for i in n:
		st["n"] = rng.randf_range(-1.0, 1.0)  # white noise for this sample
		var v: float = fn.call(float(i) / RATE, st)
		data.encode_s16(i * 2, int(clampf(v, -1.0, 1.0) * 32000.0))
	var w := AudioStreamWAV.new()
	w.format = AudioStreamWAV.FORMAT_16_BITS
	w.mix_rate = RATE
	w.stereo = false
	w.data = data
	if loop:
		w.loop_mode = AudioStreamWAV.LOOP_FORWARD
		w.loop_begin = 0
		w.loop_end = n
	return w
