# Rust & Bloom

A first-person immersive sim for adults, set in a world that was planted. Nine peoples from
different times share one map, with six centuries of history behind them. Everybody in it
lives a whole life whether you are watching or not. Something is farming them.

A first-person medically accurate 18+ adult voxel world sim where every person is simulated: body, nervous system, genome, mind, relationships, job, home and history. Towns are born, trade, build and grow on their own — near you in full detail, far away in background processes — in a dark, mechanical world with centuries of generated history and realistic biological and social topics and explicit mechanics. **For adults (18+).** The people in the world live, feel and remember, and it contains violence, injury and death; captivity and restraint; and psychological distress. It is for adults, and adult content - including sexual content - is part of it.

**18+.** Horror, erotic scenarios, sexualized androids, violence and gore.

![A town at dusk](docs/img/town.jpg)

## Play

Get the whole repository (about 400 MB on disk), then:

* **Windows:** double-click `godot_editor_files\run_windows.bat`
* **Linux:** `./godot_editor_files/run_linux.sh`

The first start unpacks the engine and imports the art, which takes a minute or two. Both
the engine and the compiled simulation are included; there is nothing to install. Linux needs
glibc 2.35 or newer (Ubuntu 22.04 or later). It wants a graphics card with Vulkan.

Those two start it with the engine that comes with it, Godot 4.8, and that is the one it is tried with. (It
opens in 4.6 and 4.7 too.)

**If the game ends by itself**, what it was doing is written down in `logs/ended_early.txt`, in the folder it
keeps your worlds in: `%APPDATA%\Godot\app_userdata\Rust & Bloom` on Windows, `~/.local/share/godot/app_userdata/Rust & Bloom`
on Linux. The title page says so the next time. Send that file along when you tell somebody of it: the program, the
machine and the last things that were opened and pressed are in it, and nobody's name, address or words.

On the title page choose **New world**, pick a people and a place, and press **Begin**.

## Keys

Everything can be rebound, with two keys each, in Settings. **F1** opens a handbook in the game:
how to begin, what everything on the screen is, and every key as it is bound now.

| | | | |
|---|---|---|---|
| W A S D, Space, Shift | walk, jump, run | Tab | bag, crafting, clothes |
| Ctrl | crouch; at a one-block gap, crawl | M | map, with each place's history; travel |
| E | use, talk, pick up | J, K, O | people you know, your standing, your party |
| Left mouse | strike, dig; with a weapon in hand, fire or swing (hold to wind up) | N, P | prices and shares, handset |
| Right mouse | place, eat; with a weapon in hand, aim or ward off; with an empty hand, open an android | F2 | look into the person you are facing |
| F | second thing to do with it | F5, F12 | see yourself, take a picture |
| R, T | load or clear a weapon (hold: look it over), or change block shape; turn it | V, B | what your body wants, the small map: show or hide |
| 1 to 9, Q, X | belt, drop, put a weapon away (and take it out again) | Alt, held | free the pointer, and press what is at the edges |
| Y | say something to whoever is in front of you | **F4** | creative mode |
| F1 | the handbook | **F6**, **F7** | the overseer's view (admin), under the skin (debug) |

**Talking.** E on somebody opens the talk window: the page of everything you have said to one
another (it is kept, and saved with the world), topics, a line to type on, and what you can do.
What is offered depends on them: nobody lets a stranger, or somebody who frightens them, hug
them. Y says something in passing instead, while life goes on. The names and the bubbles over
people's heads can be switched off in Settings, *Play*.

![The talk window](docs/img/talk.jpg)

**On the screen.** At the foot of the picture are two consoles, with your belt between them. The
left one shows health, blood and breath, and over it a window with your face and what your body
wants: green is well, amber is getting low, red is trouble. It also has the map, your purse, and
three keys for how you look at the world: your own eyes, F6 and F4. The right one opens the
people you know, the handset and your bag, and says what is in your hand. Above are the hour, the
compass and the weather, and at the upper right a small map with the name of the place and what
they call you there. What has just happened is written at the upper left, and what people say
below it. Hold Alt, or open a window, and all of it can be pressed.

![The bag, the map, the market and somebody's file](docs/img/interface.jpg)

**The map** (M) shows the places you have been to, seen, or been told of. The ring of a sign says how
large a place is, its colour whose it is, and the picture what sort of place. Wheel to look closer,
drag to move about, right button for a marker that also shows on the compass. The key at the lower
left has five pages; click a kind to see only that, more clicks add more, a double click is that kind
alone. *Bookmark* writes a place into the book above it.

![The map](docs/img/map.jpg)

**Travel.** A place you have set foot in you can go back to from anywhere: press it on the map,
and go on foot, on wheels, or by coach for a fare. The hours go by, whoever is with you comes
along, and the road costs meals and nights. The world saves itself when you get there, every
five minutes, and when you leave the game.

**Carts, coaches, bicycles and boats** stand about, and E gets on. The keys for walking drive
them, Space brakes, L lights the lantern, H rings the bell and V looks on from behind. Most of
them are somebody's.

![On the box of a coach](docs/img/coach.jpg)

**F4, creative mode.** Hunger, thirst, stamina, health and the rest stay full. Your bag (Tab) opens on a
page with everything there is in it, sorted into twenty-five types, and somewhere to write what you are looking for: a click is a stack, a right click is
one, and a folded corner has more behind it: every maker's rifles, every model's left arm, a chair as each people makes
it. Drag a thing where you want it; drag it back, and it is gone. Space twice, and
you fly: Space up, Ctrl down, Shift faster. **J** draws the person you look at into one of six
capsules at the right (Shift+J picks another capsule), and J again sets them down where you
point. They will want to know what happened.

![Everything there is, sorted: what is behind the corner of the rifles](docs/img/everything.jpg)

![Creative mode, with four people in capsules](docs/img/creative.jpg)

**The NPC collar** is in slot 8. Right mouse on a grown person closes it round their neck; the
chain runs to your hand. Hold the left button to haul, tap it to jerk, Q lets go of the end or
picks it up, and right mouse on them again takes it off. What they do about it, then and
afterwards, is up to them. Other people have eyes.

![The collar and its chain](docs/img/chain.jpg)

**Weapons.** The one in slot 7 is a Shock Stick, for cattle. With a weapon in your hand both mouse
buttons belong to it: the left lets it off or swings it, and winds it up if you hold it; the right
aims, or wards off a blow. R loads it, or clears it when it has stuck; hold R to turn it over and
look at it; X puts it away. What is in it, and what you have left, stands on the console at the
right. A weapon on the ground lies there until you bend down for it. Look at one, there or in any
bag or shop, and a card says whose work it is, what it does and what you make of it, held against
the one in your hand: green is better, red is worse.

![Sixty-four weapons, each worked out from a handful of numbers](docs/img/weapons.jpg)

**F6, the overseer's view**, looks down from above with the roofs off, while life goes on below,
stands still, or runs faster than life. Drag people about, pose them, tie ropes and chains, set
ages and moods, dress them, raise buildings, lay blocks, let animals and machines loose, have any
weapon made that anybody makes, for yourself, for the ground or for their hands, and change the
hour, the season and the weather. Each person has three switches there, and there is one of each
for everybody:

* **God Mode**: they are hurt like anybody and mend a point a second, never fall below one, and never faint.
* **Paused**: their meters stand still. Nothing else about them changes, and they do not know.
* **No hunger**: food and water stop running down, and nothing else does.

Above those are two keys that need a language model, or do more with one: **True LLM Mode** and **Background / idle**. They are described [below](#one-persons-whole-mind).

![The overseer's view, with the roof off the tavern](docs/img/overseer.jpg)

**F7** shows how the simulation is running; press it again for the full view, with
each person's nerves, plans and cone of sight; and a third time for the place itself: what its council
wants and why, what is being built, which block each builder has in mind and with whom, and who is out
exploring.

**If it stutters:** *Keep it smooth* (Settings, *Picture*) is on from the start. It watches how fast the
pictures come and takes away what is missed least until they come fast enough, and gives it back when
there is room. What you choose on that page is the most there will be.

## The world

* **Thirty-two kilometres across**, with some five hundred settlements: capitals, towns, villages, lonely
  places, ruins, and a few that are on nobody's map. Thirty-six kinds of country, from ice fields to
  jungle; caves, rivers, landmarks one can see for miles.
* **Nine peoples who build nine ways**: more than a hundred kinds of building each, and about twenty that
  nobody else has, among them cathedrals one lives in, a walking mine, a pier with a wheel on it. All of them can
  be walked through, and everything in them can be used. What turns or rises in them takes along whoever steps
  onto it: the roundabout, the lift, the big wheel.
* **No two quarters alike.** Every town is divided by the lie of the land and the depth of the purse; each
  neighbourhood has its name, its way of building and its trades. One can tell a watch house from a bakery
  across the street.
* **Weather one can watch coming**: clouds gather and throw shadows, rain begins with single drops, snow
  settles on roofs, hats and the backs of cows, and feet leave prints in it.
* **Ninety-five kinds of animal**, each country with its own, eating and eaten; by night and by day it is
  not the same ones. In a town they are kept, harnessed, milked, and chased out of the cabbages.
* There are bicycles, handcarts, carts and coaches behind horses, and rowing boats. There are no motor cars.

![Four peoples' towns](docs/img/towns.jpg)

## Androids

Meridian and Kurogane build them. In their towns there is one to every four to six people: at
library desks at three in the morning, behind counters, in the kitchens of whoever can afford one,
on scaffolds, along the gutters, under bridges. Elsewhere there is hardly one. Nobody who was born
is any different for it, but everybody has an opinion.

![Three of each: basic humanoids, fembots, nandroids, labour robots, service machines](docs/img/androids.jpg)

**The head is the android.** It is a person: a name, a temper, memories, likes and fears, and it knows
what it is, what each part of it is worth and whose it was. A torso, two arms and two legs are things
it has on. Any of them fits any other, so there are nandroids with a builder's arm and labour robots
with a pretty face, and none of them is indifferent to it.

![All twenty nandroids](docs/img/nandroids.jpg)

| | |
|---|---|
| **Basic humanoids** | flat, polite, square or modern; the commonest |
| **Fembots** | lacquered, quick, made to be looked at and mostly used for work |
| **Nandroids** | porcelain, ball-jointed, warm and easily frightened; one in a while is not frightened of anything |
| **Labour robots** | girders and hydraulics, some of them three metres tall; nothing can be sewn for them |
| **Service machines** | sweepers, crawlers, carriers, scrapbots, and heads in lamps, tills and signals |

No two models move alike. Each of them has a way of its own to stand, to walk, to hang, to be afraid and to go dark, and one
thing that only that model does when nobody has told it to do anything: the stewardess shows where the exits are, the
secretary types, and one of the nandroids says her prayers.

![Six of them with nothing to do: a stewardess, a secretary, two nandroids, a nurse, a labour robot](docs/img/android_ways.jpg)

There are twenty models of each, and each one that is made has boards of its own that make it differ from the
next. The **right mouse button** with nothing in your hand (or **F**) opens any of them: what it is made of,
what it carries, how good each part is, what it makes of you, and a key to **pick up** whoever is nothing but a
head. With a head between your hands the right button puts it down, or into a lamp, a till, a rack, a terminal or
onto a body; the left kicks one that lies there; Q throws it. It is awake all the while.

![Somebody between your own hands, and a talk with her](docs/img/android_head.jpg)

![The page of one of them: an arm is missing](docs/img/android_page.jpg)

**Parts have five grades**, from A as it left the works to E, hardly more than the frame, and each time one comes off
it loses a grade. At X it is broken: no socket will close on it, and nobody but an android factory can put it right. Rich streets
keep theirs in order; in poor ones an arm is missing, or somebody else's.

**In every modern town and capital** there is an android factory, where you can buy one, have one made,
and stand at a machine that finds every part you have with you and mends what you choose.

![The showroom of an android factory](docs/img/android_houses.jpg)

![On the bench: she has been left there to have her arm seen to](docs/img/android_bench.jpg)

**And there is a scrap works**, where they go when nobody wants them any more. In the street that is an office with a
tiled hall and a shop. You can give somebody up there for money, for a newer one, or for a fortnight; and in the shop everything
has a number on it, and came through that door. The rest goes down forty-seven metres: a shaft, galleries round it,
and a machine in every bay. Whoever is given up hangs on a rail that winds down past all of it. A head they call Auntie says
what becomes of them. Then five machines in a row relieve them of everything they have with them: one for the hands and the bag,
one for the pockets, one that shakes loose what is left, one for whatever is locked, and a broker who goes through all of it and
has a use for nearly everything. From then on they are taken apart, drained, read, pressed, melted, sold in pieces,
and now and then put together again. None of that is a show. It is done to somebody who has a name, by others who were put
together out of what was left over and mostly like their work, and it goes on when nobody looks.

![The front of the one in Meridian, and the scales in its hall](docs/img/works_front.jpg)

![Down the shaft, from one of the galleries](docs/img/works_shaft.jpg)

![Six of its machines at work: above, in Meridian; below, in Kurogane](docs/img/works_stations.jpg)

You can go down there. Every machine has a desk with levers on it, and whoever is in it can see who pulls. The red one stops
the whole floor. You can read the plate of whoever hangs there, undo their cuffs and run for the stairs with them, take an arm off a
belt, or take hold of an empty hanger yourself and see where it goes. In the counting-house a wall of drums looks for
somebody by a name, a number, or what they looked like; and as long as there is anything left of them you can have them back.

![The counting-house: somebody has been found](docs/img/works_wall.jpg)

**A head can be put to work.** A street lamp, a signal, a till, a terminal, the post one asks the way, the box beside a front door,
a box that tells fortunes: each has been built round somebody's head and has given it back the one limb that the work wants. A
hand turns your coin over, a finger points down the street, a blade comes down before your chest and folds again. Speak to whoever is in
there, and you see what else they can do. And there is a machine that makes a second one out of a head while the first
one watches; from then on there are two, and both of them remember having been the first.

![Somebody is made a second time, and looks on: from the empty stand to the open eyes](docs/img/android_twice.jpg)

![Night: a head in one's hands, and others who look on](docs/img/android_night.jpg)

**What people make of them they find out for themselves.** One was sat up with when they had the fever; one was let go, and an
android stands at their counter now; one grew up with a nandroid in the kitchen, and asks where she is when she has been sold. It goes round a town in
a week, there are letters to the mayor about it, and the watch has rules for whose fault it is. The androids for their part see who is tired, who
raises a hand, and who came back to switch them on again. Yours can be sent for food, or with a word to somebody across the town.

**One that is nobody's, or somebody else's, can be talked into coming along**: with a language model in your own
words, and without one through what the talk window offers. What it is for pulls at it all the while; a librarian who has
walked out of the library with you will want to go back, unless you give it reason not to.

**And there are nests.** On the map each has a horned head for a sign, from the first day; one has to have walked there before one can travel
there. Something from somewhere else has come down just out of sight of a town, and what it is here for is people. Its cuckoos go out at night and
look where there is light; they lie beside the road; and some of them take a man's face off a wall, that belongs to somebody who lives far
away, and come to town to look for work. They are good listeners. They take women, never a child, and nobody who is expecting one.

![The yard of a nest: somebody has just come out of the craft, and is led to a cage](docs/img/nest_yard.jpg)

Over the ground there is a yard with cages, and a head as high as a house; one goes in by the mouth. Under it there are a hall, ten bays, lofts, a
stoke and combs, and everything in there goes by those it has. They are weighed, everything they have with them is put by in a coffer, they hang on a
rail that goes round through all of it, and seventeen machines make something of them: warm bricks, balls, doors, pillars, lamps, a choir that counts,
a line that crystals grow on, bellows, wheels. Others go about under a helmet and carry what is wanted, and say they are sorry to whoever they have to
pass. One of them is the heart, and all of it beats with hers.

When they have done with the day they go up into the lofts. There they have a gallery, display stands like the one in your own bag with somebody over each of them, every
one set as somebody there likes it (and you can turn the dials of those as well); and across from it a ring in the floor, where they roll somebody who has been
closed into a ball from one to the other.

![Their gallery, up in one of the lofts](docs/img/nest_gallery.jpg)

![The hall of a nest, and what they look up at](docs/img/nest_hall.jpg)

None of them is lost. Each has a name, somebody at home who puts up bills with it, and a way back: one can walk in there on tiptoe, undo what has hold of
her, send her backwards through the machine that takes all of it off again, and bring her up the stairs. If one is caught one gets to see the
cages from the inside. And whoever comes home again knows what to look for: no breath in the cold, a face that does not blink, a dog that goes round him.

![Somebody carries what the helmet wants carried](docs/img/nest_bay.jpg)

## What they do by themselves

None of this is scripted. Each is something people sense, remember or feel, weighed with the rest:

* **Villages grow.** Every place weighs what it lacks and builds it, block by block, out of what is in its
  yard. What is not to be had is looked for, waited for, and in the end done without. Bring them timber,
  stone or glass and it goes faster: talk to a builder. People move house, found new villages, wear paths
  and lay roads between them.
* **Explorers** pack for the journey, take a friend, camp, keep a notebook, and come home or ring up with
  what they found. Then others go: to dig, to trade, to say good day, or to take it. Two places that have
  agreed send each other carts and dig a road; two that have not may come over the hill and kick in the shop doors.
* **Shops shut.** The last customers are told, and told again; the lamps go out, the sign is turned, the key
  is tried, and the keeper walks home. One quarter of a town wakes up then, with a line at the door and
  somebody seeing somebody home. There are feasts, each people's own.
* They **know what they have on**, what it is for and what has become of it, and what the place they are in
  asks for. Somebody caught in the street in a nightshirt covers up, hurries, asks for a coat, or does not
  care, and it is remembered. (Grown people only, and there is always something underneath.)
* They **write**: letters, diaries, bills, orders, recipes, things scratched into walls. All of it can be
  read, and it is about what happened.
* They **remember where things are**: water, work, shops, friends, places something bad happened.
  What they go back to they know better; what they do not use, they forget; they tell each other.
* A crime is only known to **whoever saw it**. Somebody has to find a guard and say so, or ring if
  their people have handsets, and until then nobody comes.
* They can work out that they are **being held**: no way out, a small room, walls somebody has just
  put up, others in the same clothes, how long it has been. Then they look for a way, call, try the door,
  dig if it can be dug, and lose hope or do not.
* They can have **too much company, or too little**. How fast depends on who they are. After a day
  alone most will go looking for somebody, and some will shout.
* What they feel **shows**, in posture, walk, face and gesture, from dancing on the spot to going
  down on all fours.

## A language model

The game talks without one. To give people a model's voice, open Settings, *Language model*,
and point it at any server that speaks the OpenAI chat protocol. It starts out set to
`http://10.0.0.125:5080/v1`. **Connect** reads the sampling settings, context size and chat
template from the server if it offers them.

* *Let a language model speak for people*: conversations, letters, books, what stands over a shop's door.
* *Ask it before things are decided*: councils, companies, grudges, and names for new villages.
* *Language model writes the lore* (on the New world page): it adds to the world's history.

Nobody waits for the model. Until it answers, people fall back on their own words.

### One person's whole mind

Press **F6**, choose anybody, person or android, and press **True LLM Mode**. From then on the model is *that one's* mind, and nobody else's: it decides what they do, lays plans over days and
carries them out, thinks twice about what cannot be taken back, keeps promises or breaks them, remembers, dreams, talks things over, hires somebody for what they cannot do themselves, on the board
or over the net, buys, and sells, androids with their papers too. It does so out of everything the game knows of them: what they are like, what they need, whom they love, what has been done to
them, and what they promised you. It is off for everybody to begin with, and can be on for as many as your server has patience for.

**Background / idle**, beside it, puts you behind their eyes, for a minute or all night. You see what they see, wherever they go or are taken, while your own body stands where you left it. **L** opens
the glass: needs, feelings, what they wear, hold and carry; what they think, plan and remember; whom they see and what they make of them; the way they mean to go; and every word that was said, by them or near
them. **F6** brings you back.

![Behind an android's eyes, with the glass open](docs/img/eyes.jpg)

What they remember stays theirs when it is switched off, and is there when it is switched on again. Everybody who has had it on has a folder in `agent_npcs`, beside your worlds, with their memories, every word and
every thought in plain text, and a `config.json` you may change.

## Your own skins

Press E at any mirror and choose *Add your own*: it opens a folder. Any 64x64 Minecraft-style
skin put there can be worn, slim or classic. The same shelf is in the F6 view, for other
grown-ups: choose somebody, then *What they wear*. F6 can also put a mirror wherever you like.

## Building it yourself

Install [Rust](https://rustup.rs), then run `tools/build.sh` (or `tools\build.bat`). The
simulation is in `rust/`, the Godot project in `godot/`, and the scripts that made the
machines are in `tools/blender/`. Tests: `cd rust && cargo test -p bloom_core`.

**To add to it, start at [`docs/README.md`](docs/README.md).** There is a page for every system, a
recipe for every kind of thing you might add, and the rules that keep saved worlds working.

## What was left out

* **No sexual content or nudity.** Everybody has an under-layer that does not come off, and
  there are no scenes built on sexual touching or humiliation. Romance, marriage and children
  exist; what happens in between is off screen, between willing adults.
* **Under-18s** take no part in romance, hugs, collars, ropes, capsules, clothing toggles, imported
  skins or the harvest horror. The simulation itself enforces this, not the menus.
* **Romance ends where fear or a chain begins.** Nobody who is bound, collared, held or afraid
  can be courted, hugged or asked for children.
* **Androids** are nobody's lovers. Their shells do not come off, nobody courts them, and none of them is
  or looks like a child. What is done to them is shown for what it is.
* **Motor cars** are not in it.

## Not yet tried

The latest changes were built and tested on a machine without a graphics card: how fast they
run on a real one is not known, and the Windows library was compiled but not started. The
language model features, True LLM Mode among them, were tested against a stand-in server that answers well, badly or not at all, and not against a real model. There is no
ready-made library for Macs; `tools/build.sh` should make one, but nobody has tried.
