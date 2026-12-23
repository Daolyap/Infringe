# What successful games do, and what Infringe took from them (2026-12-18)

A short survey of games close to Infringe (a pixel-physics power fantasy with gore and a story),
of game-feel practice, and of Steam's release rules. Each section ends with what changed here.

## Noita: simple rules, a reason to play with them
Noita's falling-sand world is cellular automata with simple per-pixel rules whose combinations
surprise even the developers (a dead enemy's body breaking a lantern and setting the player on
fire). Reviewers credit it with giving the old falling-sand toy a purpose by putting a roguelite
around it, and its developer says the hard part was design, not technology.
- Applied: bodies now rest on each other and heap up instead of sharing cells; torn bodies leave
  pieces that bleed rather than vanishing; blood gets on you and washes off in rain or water. All
  three are small rules that combine with what was already there (pools, rain, the disguise).
- Sources: [80.lv](https://80.lv/articles/noita-a-game-based-on-falling-sand-simulation/),
  [Game Developer, Road to the IGF](https://www.gamedeveloper.com/game-platforms/road-to-the-igf-nolla-games-i-noita-i-),
  [Dread Central review](https://www.dreadcentral.com/reviews/479865/noita-review-falling-sand-reaches-new-heights-2/).

## Prototype: consume, disguise, and an appetite
Reviews of Prototype credit its consume-and-take-their-shape loop (stealth and growth in one
act) and the antihero fantasy of not being punished for every life taken; they fault a dominant
power and a borrowed open-world structure.
- Applied: eating someone is now a visible act with consequences (the carcass stays at your
  feet, the blood stays on you), and a bloody disguise draws a policeman's long look, so feeding
  and hiding pull against each other.
- Sources: [Giant Bomb](https://giantbomb.com/wiki/Games/Prototype),
  [Destructoid review](https://destructoid.com/?p=47623),
  [Game Informer review](https://gameinformer.com/games/prototype/b/ps3/archive/2009/09/22/review.aspx).

## People Playground: the sandbox is the product
Around 175,000 English Steam reviews, Overwhelmingly Positive. It is an open-ended gore sandbox
whose store page warns about its extreme gore, with a cheap price and the Workshop.
- Applied: the sandbox (round three) stays, and the gore now persists in pieces and piles.
- Source: [Steam store page](https://store.steampowered.com/app/1118200/People_Playground).

## Game feel: hitstop, shake, impact
Vlambeer's "Art of Screenshake" shows the same shooter with and without juice; Dead Cells is
cited for pausing 2-3 frames on contact. Effects should stack (shake with zoom) but suit the
moment.
- Already here: hitstop per move, shake, zoom, slow motion on a supe breaking.
- Applied: impact frames (a two-tone frame with burst lines) on killing smashes, slams and
  wall-run slams, a supe breaking, and four kills at once (which also get a beat of slow
  motion), skipped with screen flashes off. Bonus texts merge into counts instead of stacking.
- Sources: [DK Liao's recreation of the talk](https://dkliao.itch.io/the-art-of-screenshake-recreation/devlog/451576/quick-breakdown-of-all-the-effects),
  [Game Developer on Vlambeer's advice](https://gamedeveloper.com/design/vlambeer-co-founder-shares-advice-on-building-better-action-games),
  [Bayreuth game feel notes](https://medienwissenschaft.uni-bayreuth.de/wp-content/uploads/GxD-10-Game-Feel.pdf).

## Gore in 2D
Persistent blood maps (Killing Floor 2 colours a low-resolution floor map wherever blood lands),
pixel bloodstain systems (NetherWorld), and the "basic" dismemberment of caps and generic gibs.
- Already here: per-cell stains, pooling blood, severable bones, bleeding stumps.
- Applied: harvest leaves the trunk and a pool where it happened; bursts tear every limb off;
  bone shards in the gibs; blood on your own figure.
- Sources: [Kotaku on gore systems](https://kotaku.com/the-people-trying-to-make-the-goriest-video-game-ever-1697101145),
  [NetherWorld pixel bloodstains](https://www.moddb.com/news/netherworld-pixel-bloodstain-system).

## Story: Katana Zero and Hotline Miami
Katana Zero was made to be story-heavy without making players wait through dialogue (you can
interrupt any line); Hotline Miami characterises its protagonist through play, with sparse,
cryptic scenes between levels.
- Applied: cutscenes are now staged in the game's own pixels (the place, the cast, the camera
  craning in), typed lines with voice blips, a tap finishes a line, and skipping needs a hold, so
  a stray tap never throws away a scene.
- Sources: [Red Bull interview with Justin Stander](https://redbull.com/us-en/katana-zero-developer-justin-stander-interview),
  [GameSpot review](https://www.gamespot.com/reviews/katana-zero-review-slow-motion-for-me/1900-6417126/),
  [Oskarsson, GDC narrative review of Hotline Miami](https://media.gdcvault.com/gdc2015/GameNarrativeReview/Oskarsson_HotlineMiami.pdf).

## Steam's rules
Release needs an approved store page and an approved build (two checklists); the page must be
"coming soon" for at least two weeks; a trailer and system requirements are required; the build
must match the store page's claims, launch cleanly and exit properly; the Steam Direct fee is
$100. Guides suggest at least five screenshots (eight to ten is better) and the trailer first.
- Applied: an embedded exe icon and window icon, a crash log with a message box, a first-launch
  content warning, a version on the title, end credits, store capsules and screenshots rendered
  from the engine (`tools/store`), and the checklist in `docs/STEAM.md`. The steps that need an
  account or money are marked for the owner there.
- Sources: [Steamworks review process](https://partner.steamgames.com/doc/store/Review_Process?language=english),
  [Steamworks releasing](https://partner.steamgames.com/doc/store/releasing),
  [Steamworks store assets](https://partner.steamgames.com/doc/store/assets/standard).

## The field
Superhero destruction sandboxes on Steam include MOLTYN (a pixel-destruction superhero sandbox,
Early Access announced for November 2026), Evil Superhero Simulator and Excidio. Infringe's
difference is the story, the gore and the disguise.
- Source: [GamingOnLinux on MOLTYN](https://gamingonlinux.com/2026/10/destroy-every-little-pixel-in-the-superhero-destruction-sandbox-moltyn).

---

# Round six (2026-12-19): GoreBox, People Playground, Paint the Town Red, GTA VI, Ready or Not

The owner asked for these five to be researched and used. Sources are mostly store pages, previews and review summaries; treat their claims as marketing or player opinion, not measurements.

## GoreBox: active ragdolls and the wound as content
A physics sandbox (weapons, explosives, vehicles, a spawn tool) whose selling point is dismemberment, blood that pools, and "semi realistic active ragdolls which react to wounds and scenarios". Players praise the gore and physics; they criticise bugs, performance and stiff death animations.
- Applied: the wounded don't just lie there. Anyone who can't stand but is still conscious crawls away from you on their elbows, smearing blood. THE WOUNDED toy shows the range.
- Sources: [Steam store page](https://store.steampowered.com/app/2027330/GoreBox/), [review summary](https://vaporlens.app/app/2027330/gore_box).

## People Playground: injury as a simulation
Ragdolls take damage modelled on blood loss, fractures and organ failure; objects have properties (weight, sharpness, conductivity, heat) and the interactions produce behaviour nobody scripted. A huge, positive review base for a solo 2D project.
- Applied: an injury model. People carry blood: stumps bleed until it's gone, other wounds slow and close. Below 60 they go pale, below 22 they drop out cold, at 0 they die. Hard landings and blows snap limbs: a broken leg limps, two can't stand, a broken arm drops the gun. Fire chars. The sandbox's inspector shows all of it for the person under the cursor.
- Sources: [Steam store page](https://store.steampowered.com/app/1118200/People_Playground/), [Gamepressure](https://gamepressure.com/games/people-playground/zc6123), [EverybodyWiki](https://en.everybodywiki.com/People_Playground).

## Paint the Town Red: anything is a weapon, and hits show
A first-person melee brawler with voxel gore: "when you hit an enemy really hard, a lot more changes about their appearance than just adding a blood splatter". Weapons are picked up, swung, thrown, and wear out. Critics found the moveset thin and liked the huge brawls.
- Applied: holding someone, LMB swings them as a club through everyone in the arc; the body wears out and comes apart on the fourth swing (RMB still throws). A lamp post rips out of the pavement as a club with seven hits, smashes down overhead, or flies like a spear that impales. Survivable blows show on faces and clothes: a split lip, a swollen eye, then a face of blood. Fractures show bone.
- Sources: [Steam store page](https://store.steampowered.com/app/337320/Paint_the_Town_Red/), [TechRaptor review](https://techraptor.net/gaming/reviews/paint-town-red-review), [TechRaptor preview](https://techraptor.net/gaming/previews/paint-town-red-preview-splattering-siliness), [GamingTrend review](https://gamingtrend.com/reviews/bloody-knuckles-paint-the-town-red-review/), [OpenCritic](https://opencritic.com/game/11742/view).

## GTA VI: witnessed crime, reactive NPCs, social media
From the 2026 gameplay reveal and previews: a crime must be witnessed or set off an alarm before police come; responders get details of the crime and the suspect (reports say what you wear and drive). NPC reactions shift with the profile you build. Crimes are judged by severity. Social media is mentioned in previews but not detailed.
- Infringe already had witnesses who phone it in and describe your coat. Applied: **the Feed**. People filming you post the clip after 3.5 seconds of footage. It raises the heat, a card shows its views climbing, and the debrief counts clips and views, a soul per 100,000. Kill a filmer first and it's DELETED; a kill on camera is a style bonus.
- Sources: [TechSpot](https://www.techspot.com/news/113647-gta-6-80-hour-story-3x-bigger-map.html), [Game Informer](https://gameinformer.com/2026/08/27/grand-theft-auto-vi-trailer-provides-lengthy-first-look-at-gameplay-including-story), [GTABase preview roundup](https://www.gtabase.com/articles/gta-6/first-official-gta-6-preview-reveals-new-gameplay-details), [Engadget](https://engadget.com/2246846/things-you-may-have-missed-gta-6-extended-look/).

## Ready or Not: morale, surrender, fake surrender, flashbangs
Suspects have morale; compliance shouts, less-lethal weapons, breaching, gunfire and ordnance drain it, and at zero they drop their weapons and give up. Some fake surrender and fire. Shooting the restrained is punished. Flashbangs and tear gas are core tools.
- Applied, turned round for a monster: police and soldiers carry nerve. Watching their own die nearby drains it, far more when it's ugly; so do being hurt, the clap, a sonic boom and a finisher. When it breaks, DECON hunters run and the rest mostly kneel, hands up, gun dropped, begging. A fifth of soldiers are faking and come up shooting when your back is turned. Killing the surrendered is an EXECUTION for style (rewarded, not punished: there's no good path). DECON lobs flashbangs at three stars.
- Sources: [Wikipedia](https://www.wikipedia.org/wiki/Ready_or_Not_(video_game)), [Switchblade Gaming guide](https://www.switchbladegaming.com/ready-or-not/beginners-guide-33/), [Windows Central](https://www.windowscentral.com/ready-or-not-great-swat-sim-controversial-undertones), [GamingBolt guide](https://gamingbolt.com/ready-or-not-guide-15-essential-tips-and-tricks).

---

# Round eight (2026-12-22): why missions feel samey, and how to stand out

The owner found the missions "kind of samey and fairly straight forward" and asked for the juice and feel of popular games with similar mechanics, and for something that stands out on Steam. Sources are reviews, previews, interviews and store pages, read as opinion. The owner chose bigger set pieces, menus as "living ship + tabloids", and a rebuild of every story mission.

## The competition: MOLTYN
A superhero destruction sandbox where every pixel is simulated, with a story campaign, kaiju, a rival copy of you and a level editor. Early Access on 12 November 2026, well reviewed as a demo.
- So: pixel destruction isn't a selling point by itself. Ours are being the monster, the injury and nerve simulation, the staged missions and a town with a voice (its newspaper).
- Source: [Steam store page](https://store.steampowered.com/app/4992430/MOLTYN/).

## Power fantasies whose missions wore thin: Prototype, Destroy All Humans
Prototype's movement and Web of Intrigue were praised; its missions were called repetitive and its disguise missions dull. The Destroy All Humans remake was marked down for short, repetitive missions and stealth that fails you at once.
- Applied: no two story directives share a structure. Each has three or four stages with different verbs. Failing a stage's rule restarts the stage, never the directive, and dying offers the stage you reached.
- Sources: [Destructoid](https://destructoid.com/?p=47623), [GameSpot user reviews](https://www.gamespot.com/prototype-2009/user-reviews/2200-583933/), [VideoGamer](https://www.videogamer.com/?p=166447), [GameSpot on Destroy All Humans](https://www.gamespot.com/reviews/destroy-all-humans-review-resistance-is-futile/1900-6417516/), [Trusted Reviews](https://www.trustedreviews.com/reviews/destroy-all-humans-remake/), [WCCFTech](https://wccftech.com/review/destroy-all-humans-2000-game-odyssey).

## Staged moments inside a sandbox: Hitman, Shadow of War
Hitman scripts opportunities inside a sim that would run without them, though too many markers become overbearing. The Nemesis system puts crafted surprises inside systemic pools.
- Applied: a set piece (tram, airliner, Ferris wheel, GOLIATH) is a physical thing in the same simulation. A train stopped, steered or thrown into a house all count, and the tower falls because the plane hit it. One objective line, one marker.
- Sources: [PC Gamer on Hitman](https://pcgamer.com/hitman-the-complete-first-season-review), [GameSpot on Hitman 3](https://Gamespot.com/reviews/hitman-3-review-perfect-execution/1900-6417632/), [Game Developer on Nemesis](https://gamedeveloper.com/design/upgrading-the-nemesis-system-for-i-middle-earth-shadow-of-war-i-).

## Pace: Katana Zero, Carrion
Short segments, instant restarts and dialogue you can cut off; self-contained zones without a quest log.
- Applied: stages are checkpoints, cutscenes skip, and later stages are hidden on the front page until you've seen them.
- Sources: [PC Gamer on Katana Zero](https://www.pcgamer.com/katana-zero-review/), [Red Bull interview](https://redbull.com/us-en/katana-zero-developer-justin-stander-interview), [Game Developer on Carrion](https://www.gamedeveloper.com/design/carrion-game-level-designer-krzysztof-chomicki-on-managing-amorphousness-gravity-and-screams).

## Feel
The usual list: a brief freeze on hits, the camera kicked by the blow, shake that dies quickly.
- We already had hit freezes, shake, zoom and impact frames. Applied: the camera now lurches the way the blow went and springs back in about a tenth of a second (`Game::kick`), scaled by the screen shake setting.
- Sources: [Game Developer on Vlambeer](https://gamedeveloper.com/design/vlambeer-co-founder-shares-advice-on-building-better-action-games), [infovore](https://infovore.org/?p=5275), [Game Design Skills](https://gamedesignskills.com/game-design/game-feel/).

## Menus that belong to the world: Persona 5, Dead Space
Both are remembered for interfaces that could belong to no other game.
- Applied: your side is flesh, the town's is print. See the handover.
- Sources: [Giant Bomb on Dead Space's UI](https://www.giantbomb.com/profile/gamer_152/blog/markers-i-a-deep-dive-into-dead-spaces-ui/249377/), [Super Jump's top five UIs](https://medium.com/super-jump/top-5-best-video-game-uis-db941d6a9357).

---

# Round nine (2026-12-23): maps that differ, and reasons to come back

The owner asked for diversity in maps, replayability, and the best features of nine games made to fit this one. People Playground, Paint the Town Red, GoreBox and GTA VI were researched in round six. What follows is reviews, store pages and guides, read as opinion; where a search found nothing on a feature, it says so.

**What we had wrong:** seven of nine maps were one flat street with different buildings. New maps had to be new shapes of place.

## Helldivers 2: signals and conditions
Reviews credit chaos you cause yourself (friendly fire is always on), a simulation that produces accidents, and a war that keeps changing. Its wiki describes operation modifiers that stack with difficulty, optional objectives on site, and environmental conditions tied to the planet.
- Applied: six calls to the ship, spelled out by hand under fire, that hit you too; ten night conditions; generated operations with optional finds; a county war where the other side moves.
- Not found by search: how its signal codes are designed. Ours are our own.
- Sources: [NME](https://www.nme.com/reviews/helldivers-2-review-3587321), [Yahoo](https://tech.yahoo.com/gaming/articles/helldivers-2-review-235512206.html), [GamesRadar on its live changes](https://gamesradar.com/helldivers-2-has-been-a-masterclass-in-making-live-service-games-fun-from-handling-balance-patches-to-surprising-players-with-unannounced-updates), [wiki: modifiers](https://helldivers.wiki.gg/wiki/Operation_Modifiers), [wiki: conditions](https://helldivers.wiki.gg/Environmental_Conditions).

## Teardown: the plan, then the clock
Heists you prepare for as long as you like and then run against an alarm; critics found the campaign uneven and the preparation the best of it. Its buildings can stand on one voxel.
- Applied: the heist operation. Look round in disguise, open walls first, and the first case taken starts the clock. Our buildings already fall when undercut.
- Sources: [PC Gamer](https://www.pcgamer.com/teardown-review/), [GameSpot](https://www.gamespot.com/reviews/teardown-review-came-in-like-a-wrecking-ball/1900-6417871/), [NME](https://www.nme.com/reviews/teardown-review-3214653).

## Valheim: places with an owner
Each biome is harder than the last and held by a boss you choose when to face; food is preparation. Reviewers' complaint is grind.
- Applied: the war map's districts, each taken by a last operation against its supe; what you eat matters. Raids: guides say events come from what you've killed, one at a time; ours are DECON coming for a district you hold.
- Sources: [Shacknews](https://www.shacknews.com/article/150866/valheim-10-review-worth-the-wait), [PC Gamer](https://www.pcgamer.com/valheim-review/), [Prima on raids](https://primagames.com/gaming/valheim-what-are-raids-and-how-to-survive-them-guide), [Forsaken powers](https://valheim.fandom.com/wiki/Forsaken_power).

## BeamNG.drive: the crash is the content
Vehicles are nodes and beams, so they bend where they're hit and shed doors and wheels. The store page sells the damage model first.
- Applied: a 9x4 lattice per vehicle, parts that come off as bodies, drivers through windscreens, pile-ups that chain, and driving.
- Sources: [Steam](https://store.steampowered.com/app/284160?l=english), [BeamNG on its physics](https://beamng.com/game/about/physics), [Wikipedia](https://en.wikipedia.org/wiki/BeamNG.drive).

## Red Dead Redemption 2: strangers, and Dead Eye
Praised for people met on the road and a world that reacts; criticised for rigid missions. Dead Eye slows time, lets you mark several targets, then hits them all.
- Applied: the hunting sense (mark limbs, then strike them all in one blur), encounters, and districts that remember.
- Not found by search: details of its regional bounties.
- Sources: [PC Gamer](https://www.pcgamer.com/uk/red-dead-redemption-2-review), [Game Informer](https://www.gameinformer.com/review/red-dead-redemption-ii/an-open-world-western-for-the-ages), [Dead Eye wiki](https://reddead.fandom.com/wiki/Dead_Eye_Targeting), [How Dead Eye works](https://vulkk.com/2020/04/13/how-dead-eye-works-in-red-red-redemption-2/).
