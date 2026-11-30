class_name Beam
extends Node3D
## A transport beam (PLAN D25): an open column of light with bands flowing
## up or down and a glow at its foot. Used for descending to the city,
## being recalled, abducting a specimen and the ship's beam pad. `intensity`
## eases toward `target`; `life` > 0 fades it out and frees it.

const SHADER := preload("res://shaders/beam.gdshader")

var intensity := 0.0
var target := 1.0
var life := -1.0
var _mat: ShaderMaterial
var _light: OmniLight3D
var _mesh: MeshInstance3D


## A beam standing on `foot`, `height` tall. `flow` +1 rises, -1 falls.
static func make(parent: Node, foot: Vector3, height: float, radius: float, colour: Color, flow := 1.0) -> Beam:
	var b := Beam.new()
	b.name = "Beam"
	parent.add_child(b)
	b.global_position = foot
	b.setup(height, radius, colour, flow)
	return b


func setup(height: float, radius: float, colour: Color, flow := 1.0) -> void:
	_mat = ShaderMaterial.new()
	_mat.shader = SHADER
	_mat.set_shader_parameter("colour", colour)
	_mat.set_shader_parameter("flow", flow)
	_mat.set_shader_parameter("intensity", 0.0)
	var cyl := CylinderMesh.new()
	cyl.top_radius = radius
	cyl.bottom_radius = radius
	cyl.height = height
	cyl.cap_top = false
	cyl.cap_bottom = false
	cyl.radial_segments = 32
	cyl.rings = 1
	_mesh = MeshInstance3D.new()
	_mesh.mesh = cyl
	_mesh.material_override = _mat
	_mesh.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	_mesh.position.y = height * 0.5
	add_child(_mesh)
	# An inner core, thinner and brighter.
	var core := MeshInstance3D.new()
	var cc := cyl.duplicate() as CylinderMesh
	cc.top_radius = radius * 0.45
	cc.bottom_radius = radius * 0.45
	core.mesh = cc
	core.material_override = _mat
	core.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	core.position.y = height * 0.5
	add_child(core)
	_light = OmniLight3D.new()
	_light.light_color = colour
	_light.omni_range = radius * 5.0 + 3.0
	_light.light_energy = 0.0
	_light.position.y = 1.0
	add_child(_light)


func set_colour(c: Color) -> void:
	_mat.set_shader_parameter("colour", c)
	_light.light_color = c


## Fade out over `seconds`, then free. (A beam with `life` set fades in its
## last 0.8 s on its own.)
func fade(seconds := 0.6) -> void:
	target = 0.0
	life = seconds


func _process(dt: float) -> void:
	if life > 0.0 and life < 0.8:
		target = 0.0
	intensity = move_toward(intensity, target, dt * 2.5)
	_mat.set_shader_parameter("intensity", intensity)
	_light.light_energy = intensity * 2.5
	if life > 0.0:
		life -= dt
		if life <= 0.0:
			queue_free()
