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
