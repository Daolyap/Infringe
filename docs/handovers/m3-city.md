# Handover: check-in (M2 close-out + M3 first city)

Everything agreed for this check-in is in:

- **Cheaper massacre.** Physics dropped about half in the cloud measurements.
- **Eight modern civilians.**
- **Panic and flee.**
- **The first endless city.**

## What's new

- **You start in the city.** It streams in around you, on foot or leaping.
- **The test range** is still there: F1 > World > Teleport to `range` / `gore_pad` / `bench`. Teleport to `city` to come back.
- **People:** about 24 civilians on the pavements near you, of eight body types. Violence makes them panic and run. A fleeing person can still be punched, grabbed or burst mid-stride.
- **Buildings:**
  - A solid hit (a haymaker, or a slam next to one) turns a building into structure, then smashes where you hit.
  - Take out enough of a ground floor and it collapses storey by storey, into rubble.
  - A building's facade looks the same before and after breaking up.
- **Blood in the street** is decals: hits on the road, pools under bodies, spatter on walls.
- **Massacre bench:** blood, guts and gibs are cheaper, and distant gore is lighter. In the cloud, the physics step fell from 47 ms to 24.5 ms, and the worst frame from 102 ms to 44 ms.

## Try

1. **Walk down the street.** Leap onto a roof (Ctrl held, then Space; look up to go higher) and look out over the city.
2. **Kill someone in the street.** Watch everyone nearby react and run. Chase them.
3. **Haymaker a building's ground floor.** Several hits along the base bring it down.
4. **Slam into a crowd on the pavement**, then look at the street and the walls.
5. **Leap far in one direction for a while.** Blocks should keep appearing ahead (behind fog) and disappear behind you.
6. **F3:** the City line shows blocks, buildings, how many are broken up, people and blood decals.

## Send back

- **FPS:** standing in the street, on a rooftop, and during a building collapse (V-Sync off: F1 > Performance).
- **Hitches** while running or leaping across the city (blocks loading).
- **The city's look:** the facades are a placeholder shader. Should a modular building kit (real geometry, doors, ledges, signage) come next, or gameplay first (more powers, police)?
- **Anything floating, stuck, or vanishing.**
