# Handover: a British town, its map, vehicles and the AI

Your notes:
- "why are the streets so wide?" and "make it look British", with parody shops: corner shops, bossman shops, supermarkets, vape shops, chippies, food stands, pubs, restaurants, barbers, shopping centres;
- "if we need to scrap the procedural for a more detailed city, I'm happy with that, as long as the map is big enough";
- "proper vehicle models";
- then: "pay a lot of attention to the AI ... the way a hostile NPC fights, and a civilian NPC flees".

All four are in this build.

## Get it
The zip sent with this page, `Infringe-windows-0.0.1-d2f5779.zip` (the CI artifact `Infringe-windows` on the PR has the same build). Unzip it and run `Infringe.exe`. The source is on the branch `claude/determined-mendel-lgrxjy`.

## The town
- **British proportions.**
  - Roads are a lane each way plus a parked car at the kerb: about 15.6 m from shopfront to shopfront (it was 22 m).
  - Pavements are 3 m.
  - Traffic drives on the left.
- **Terraces.**
  - The high street and residential blocks are terraced rows round the edge of each block.
  - Shops have flats above, under pitched slate roofs with chimney stacks or flat roofs with parapets.
  - Residential streets have coloured front doors and bay windows.
  - Taller blocks stand in some central yards.
- **Shops with names.** 137 parody names across 24 types. The pubs are yours (The Brown Shit, The King's Knob, The Mate's Mate, The Swimming Nut, The Goth & Baddie, The Horsepower, The Fox & Fiddle & Fondle) plus The Royal Oaf, The Three Legless, The Spoons & Regret, The Nag's Bladder, The Dog's Dinner, The Pickled Ferret and The Coach & Hearses. The chains get the same treatment: Tesgo, Painsbury's, Asdont, Liddle, Kentucky Fraud Chicken, Greggors, Boats, Ladbloke's, Paddy Poorer, Pizza Hurt, Costalot Coffee, Pret A Mangle, Poundlad, Carphone Wearhouse, Cash Convertibles, the Westfeel Shopping Centre and more. Every name is in `data/shops.json`: edit them, then run `python3 -I pipeline/signs/make_signs.py`. Types:
  - corner shops, "bossman" chicken shops, supermarkets, vape shops, chippies;
  - kebab shops, cafés, pubs (painted ground floors and hanging signs);
  - barbers, bookies, charity shops, phone repair, launderettes, estate agents, takeaways and more;
  - TO LET units boarded up.
  - Shop glass is dark by day and lit in the shop's colour at night.
- **British street furniture:**
  - red pillar boxes and red phone boxes;
  - zebra crossings with Belisha beacons;
  - double yellow lines;
  - wheelie bins outside houses;
  - burger vans;
  - bollards, roadworks barriers and cones (always in the gutter, never in a lane).
- **The map is now authored.** The generator stays, but it follows a hand-drawn plan, `data/map/town.json`:
  - 40 × 40 blocks, which is **4 × 4 km**; one letter per 100 m block, so it is editable by hand.
  - **Districts:** a high-street town centre (you start on it), terraced residential streets, estates (slab tower blocks in grass), an office quarter, a plaza, parks and an industrial edge of warehouses.
  - **Landmarks:**
    - a **shopping centre** with its name lit over glazed entrances;
    - a **railway station** with platforms, canopies and track;
    - a **river** with bridges, embankment paths and railings.
  - Fields lie beyond the plan.
  - Buildings get lower away from the centre.

## Behind the rows
Your note: "what's with all this empty space?" (the middle of every block behind the terraces was bare paving). Now:
- **Behind houses:** a back garden per house, with fences between them, a lawn, and often a shed, a washing line or a tree. A back fence or brick wall with a gate opens onto a **back alley**.
- **The middle of a housing block** is one of:
  - **allotments**: soil plots with rows of veg, sheds and greenhouses;
  - **lock-up garages**: two rows facing a tarmac court, a car or two;
  - **a green**: grass, trees and benches.
- **Behind shops:** walled **service yards** with big commercial bins, rubbish bags, pallets and the odd skip, then a **service road**, and a **car park** with marked bays, parked cars and a pay machine (or the tall block, where there is one).
- Fences, walls, sheds, bins and skips are all breakable and throwable like the street props. The parked cars make cover for a fight.

## Vehicles
- Built from real proportions in my own Blender script (no downloads), ten kinds:
  - **Cars:** hatchback, saloon, estate, SUV, black cab.
  - **Service vehicles:** police car (Battenberg livery and a light bar), van, ambulance.
  - **Large vehicles:** double-decker bus, lorry.
- **Details:** bevelled bodies, wheel arches, tapered glasshouses, lights, bumpers, mirrors and UK plates (white front, yellow rear, made-up registrations).
- **Wheels turn** as they drive. Civilian paint varies.
- **Weights vary by kind**, from about 1,150 kg (hatchback) to 2,300 kg (van), so a punch or throw moves each differently.
- Police response cars are the police model with a flashing light bar; army trucks are lorries.

## The AI

### Civilians fleeing
- **They run from where you are now.** If you cut round in front of them, they turn back.
- **They run the street,** down the pavement either way, instead of running into the nearest shopfront.
- **About half dive into the nearest shop doorway** that isn't toward you, and are gone. The street empties as people take shelter.
- **Some glance back over their shoulder** while running: a few backward steps facing you, then they turn and sprint.
- **Close to you, some trip** in the scramble, sprawl, and get back up.

### Police, gangs and the army in a gunfight
- **They take cover** behind what stands between them and you:
  - parked cars (the main cover on a British street);
  - phone boxes, bins, corners.
- **Low cover:** they crouch behind it and rise to fire a burst over it, then drop again.
- **Tall cover:** they step out to the side to fire.
- **They reload,** crouched in cover, every few bursts. That's your opening.
- **About one in three flanks:** they pick cover off to the side of your line, so the fire comes from more than one direction.
- **No two share a spot,** and they keep their spacing.
- **They change cover** when you get round it. Rush them and they give up cover and back away firing.
- **Morale:**
  - It falls with the slaughter around them (deaths, bursts and gore nearby) and with being hit.
  - Broken, they run for a few seconds, then regroup and come back.
  - SWAT and soldiers hold out longer; gang members break sooner.
- **They throw themselves aside** from a car flying at them (thrown or wrecked).

## Also fixed
- **Buildings now come all the way down.** Rubble from a smashed ground floor could freeze under a building and hold the whole thing up a couple of metres. Falling floors now crush through what they land on and pancake to the ground.
- **The rival only throws cars it can reach.** It used to walk at the back wall of a terrace for a car parked behind it.
- **People don't get stuck half-up.** Someone left perched on a car or slumped against a wall now stands up where they are.
- **A mugger no longer takes cover from the person he's robbing.** Officers only hide from people who can shoot back.

## What to try
1. **The town.** Start aboard, descend, and walk the high street. Read the shop names. Fly up and look into the back of a block: gardens, alleys, allotments, garages, car parks.
2. **The map.** Fly up high (double-tap jump) and look for the river, the station and the shopping centre. The centre's name is lit at night (F1 > World > Time of day > Night).
3. **Vehicles.** Watch the traffic, then punch and throw a few different kinds.
4. **Civilians fleeing.** Punch someone in a busy part of the high street. Watch where people run: down the street, into shops, looking back. Then run round in front of a fleeing group.
5. **A gunfight.** Raise the alert to two or three stars and let the police come. Watch them take cover behind parked cars, peek and fire.
   - Hit them while they reload.
   - Throw a car at a group: they dive.
   - Kill a few messily: the rest should break and run, then come back.
6. **Performance (F3).** Watch the numbers on the high street and in a gunfight with 6+ officers. The cover search is light (a few rays per officer every second or two), but your numbers are what count.

## What to send back
- **The town:** does it read as a British town? Which shop names land, and which don't? Do the backs of the blocks feel full enough now? What's missing (interiors, more shop types, chain-parody names, a market)?
- **The map:** is 4 × 4 km big enough, and does the layout work? You can redraw `data/map/town.json` yourself if you want a different town.
- **Vehicles:** do they look right? Anything you want added (motorbikes, a tram, scaffold lorries, ice-cream vans)?
- **Civilians:** does the fleeing look believable? Too many hiding? Too much tripping?
- **Police:** are the fights more interesting? Are they too hard or too easy now that they hide? Is the morale break too soon or too late?
- **F3 numbers** on the high street and in a gunfight.
