class_name Prof
extends RefCounted
## A tiny CPU profiler: microseconds per label, summed between resets.
## Off unless `enabled` (perf tests turn it on); costs one bool check off.
##   var t := Prof.t0()  ...  Prof.add("ragdoll.physics", t)

static var enabled := false
static var totals: Dictionary = {}
static var counts: Dictionary = {}


static func t0() -> int:
	return Time.get_ticks_usec() if enabled else 0


static func add(label: String, start: int) -> void:
	if not enabled:
		return
	totals[label] = float(totals.get(label, 0.0)) + float(Time.get_ticks_usec() - start)
	counts[label] = int(counts.get(label, 0)) + 1


static func reset() -> void:
	totals.clear()
	counts.clear()


## "label ms/frame" lines, biggest first.
static func report(frames: int) -> String:
	var keys := totals.keys()
	keys.sort_custom(func(a: Variant, b: Variant) -> bool: return float(totals[a]) > float(totals[b]))
	var out := PackedStringArray()
	for k: String in keys:
		out.append("%s %.2f ms" % [k, float(totals[k]) / 1000.0 / maxf(frames, 1)])
	return ", ".join(out)
