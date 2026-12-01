# Handover: a living world (city and ship)

Your note: the ship isn't detailed enough and looks dry, the same with the streets and buildings, and the world should feel alive (RDR, GTA, Spider-Man, Destroy All Humans). This round goes after all of that, in the ink look you chose.

## Get it
The zip sent with this page, `Infringe-windows-0.0.1-<commit>.zip`: unzip it and run `Infringe.exe`. It is also on the branch `claude/determined-mendel-lgrxjy`.

## The city
- **Colour.** Buildings in cream, terracotta, sandstone, brick, slate blue, sea green, ochre and white stone, instead of greys.
- **The sky.** A real blue sky with clouds, which turn warm at dusk and grey-blue at night. A warmer sun. Light haze that tints distance blue instead of fogging it grey.
- **A skyline.** Towers ring the horizon in every direction, downtown clusters included, lit at night. The city now reads as big rather than ending in fog.
- **Buildings have life on them:**
  - iron fire escapes with stairs on the brick blocks;
  - balconies on the modern ones;
  - drainpipes and air-conditioners hung under windows;
  - neon strips over shops;
  - antennas, satellite dishes and lit billboards on the roofs.
  - Signs and billboards glow brighter at night.
- **Street furniture:**
  - café tables with umbrellas outside shops;
  - newspaper boxes and mailboxes;
  - a street sign and bollards on each corner;
  - newsstands;
  - manholes, some steaming;
  - now and then a coned-off patch of roadworks.
  - It's all breakable like the old props.
- **Life:**
  - **Pigeons** peck about on the pavements near you and burst into the air when you walk up, or when anything violent happens nearby. They circle off and land somewhere else.
  - **Gulls** wheel high overhead by day.
  - **Airliners** cross the sky, with blinking lights at night.
  - **People** stand about in twos and threes talking, and stop to look in shop windows instead of all walking. They shift and look around while they stand, and a scare breaks the group up.

## The ship
- **Structure:** ribs arching up the dome, conduits running above the window, pipes down the walls, cables slung across the dome, glowing channels in the floor running out from the table.
- **Screens:** columns of alien glyphs scrolling and waveforms pulsing, on the window consoles and on two new workstations by the beam pad.
- **Atmosphere:** haze in the air, so the planet's light and the Eye's lamp fall in soft shafts, with glowing motes drifting through the room.
- **The crew:** three robed, hooded attendants with glowing eyes glide between the stations, the tanks and the table, and stop to tend each one.

## What to try
1. Start aboard. Walk the bridge, watch the attendants and stand at the window.
2. Descend. Walk a street by day, then F1 > World > Time of day > Dusk and Night.
3. Walk up to a pigeon flock, then punch someone near another one.
4. Fly up high and look at the skyline.
5. **Performance:** this adds the haze on the ship (volumetric fog, on the GPU) and more geometry in the city (still one draw per block for the trim). Watch F3 in both places. If the ship is heavy, the tuning panel (F2) has `render.ship_haze`: set it to 0 and re-board.

## What to send back
- Does the city feel alive yet? What's the biggest thing still missing: more people, more traffic, sounds, interiors, shop signs with names, weather, something else?
- The ship: does it read as an alien vessel now? Do you want the crew to do more (talk to you, react to your corruption)?
- Too much or too little: haze, motes, birds, clouds.
- F3 numbers in the city and aboard.
