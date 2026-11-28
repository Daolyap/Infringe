class_name FxRng
extends RefCounted
## Cosmetic randomness only (particle jitter, which sample plays). Never use
## it for anything that affects gameplay; that is GameRng's job.

static var _rng := RandomNumberGenerator.new()


static func randf() -> float:
	return _rng.randf()


static func randf_range(from: float, to: float) -> float:
	return _rng.randf_range(from, to)


static func reseed(p_seed: int) -> void:
	_rng.seed = p_seed
