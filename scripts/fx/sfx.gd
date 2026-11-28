class_name Sfx
extends RefCounted
## Sound events (placeholder until the audio pass, PLAN D9/D13). Gameplay
## code already names its sounds ("sever", "bone_break", "body_fall"...);
## for now they are only recorded, so tests can check they fire. The real
## player (positional, pooled, occluded, picked by the owner from review
## pages) replaces the body of `at` without changing callers.

static var recent: Array[String] = []


static func at(_from: Node, event: String, _pos: Vector3) -> void:
	recent.append(event)
	if recent.size() > 64:
		recent.pop_front()
