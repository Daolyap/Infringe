class_name Ballistics
extends RefCounted
## Projectile penetration by energy against tissue resistance (DESIGN §6.2).
## Pure functions so they test headless. Units: J, m, kg, m/s.

## Energy a round loses per metre of soft tissue.
const FLESH_J_PER_M := 2000.0
## Extra energy spent crossing a bone.
const BONE_J := 60.0
## Brass and spring inside a Tallyman cost more.
const BRASS_J := 110.0


static func kinetic(mass: float, speed: float) -> float:
	return 0.5 * mass * speed * speed


static func speed_for(mass: float, energy: float) -> float:
	return sqrt(maxf(energy, 0.0) * 2.0 / mass)


## Energy a round deposits crossing `path_len` metres of tissue (plus a bone
## if `hits_bone`), and what it keeps if it exits. Returns Vector2(deposited, remaining).
static func penetrate(energy: float, path_len: float, hits_bone: bool, brass := false) -> Vector2:
	var cost := path_len * FLESH_J_PER_M + ((BRASS_J if brass else BONE_J) if hits_bone else 0.0)
	if cost >= energy:
		return Vector2(energy, 0.0)
	return Vector2(cost, energy - cost)


## Ray (origin o, unit dir d) against a capsule (segment a-b, radius r).
## Returns Vector2(t_enter, t_exit) along the ray, or Vector2(INF, INF) on a miss.
static func ray_capsule(o: Vector3, d: Vector3, a: Vector3, b: Vector3, r: float) -> Vector2:
	# Sample-free exact method: intersect infinite cylinder, then the end spheres.
	var t_in := INF
	var t_out := -INF
	var ba := b - a
	var baba := ba.dot(ba)
	var oa := o - a
	var bard := ba.dot(d)
	var baoa := ba.dot(oa)
	var k2 := baba - bard * bard
	var k1 := baba * oa.dot(d) - baoa * bard
	var k0 := baba * oa.dot(oa) - baoa * baoa - r * r * baba
	if absf(k2) > 1e-12:
		var h := k1 * k1 - k2 * k0
		if h >= 0.0:
			h = sqrt(h)
			for t: float in [(-k1 - h) / k2, (-k1 + h) / k2]:
				var y := baoa + t * bard
				if y >= 0.0 and y <= baba:
					t_in = minf(t_in, t)
					t_out = maxf(t_out, t)
	for c: Vector3 in [a, b]:
		var s := _ray_sphere(o, d, c, r)
		if s.x < INF:
			t_in = minf(t_in, s.x)
			t_out = maxf(t_out, s.y)
	if t_in == INF:
		return Vector2(INF, INF)
	return Vector2(t_in, t_out)


static func _ray_sphere(o: Vector3, d: Vector3, c: Vector3, r: float) -> Vector2:
	var oc := o - c
	var b := oc.dot(d)
	var cc := oc.dot(oc) - r * r
	var h := b * b - cc
	if h < 0.0:
		return Vector2(INF, INF)
	h = sqrt(h)
	return Vector2(-b - h, -b + h)


## Ray against an oriented box (xf: box centre and axes; size: full extents).
static func ray_box(o: Vector3, d: Vector3, xf: Transform3D, size: Vector3) -> Vector2:
	var inv := xf.affine_inverse()
	var lo := inv * o
	var ld := (inv.basis * d)
	var half := size * 0.5
	var t0 := -INF
	var t1 := INF
	for i in 3:
		if absf(ld[i]) < 1e-12:
			if lo[i] < -half[i] or lo[i] > half[i]:
				return Vector2(INF, INF)
		else:
			var ta := (-half[i] - lo[i]) / ld[i]
			var tb := (half[i] - lo[i]) / ld[i]
			t0 = maxf(t0, minf(ta, tb))
			t1 = minf(t1, maxf(ta, tb))
	if t0 > t1 or t1 < 0.0:
		return Vector2(INF, INF)
	return Vector2(t0, t1)


## Closest distance between a ray chord (p0..p1) and a bone line (a..b).
static func segment_distance(p0: Vector3, p1: Vector3, a: Vector3, b: Vector3) -> float:
	var u := p1 - p0
	var v := b - a
	var w := p0 - a
	var aa := u.dot(u)
	var bb := u.dot(v)
	var cc := v.dot(v)
	var dd := u.dot(w)
	var ee := v.dot(w)
	var den := aa * cc - bb * bb
	var s := 0.0
	var t := 0.0
	if den > 1e-12:
		s = clampf((bb * ee - cc * dd) / den, 0.0, 1.0)
	t = clampf((ee + s * bb) / cc, 0.0, 1.0) if cc > 1e-12 else 0.0
	s = clampf((t * bb - dd) / aa, 0.0, 1.0) if aa > 1e-12 else 0.0
	return ((p0 + u * s) - (a + v * t)).length()
