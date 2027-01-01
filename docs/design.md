# Design of КЛАНКЕР БОКС

## The machine

* HD64180 at 6.144 MHz.
  The boot ROM leaves one wait state for memory and three for I/O.
* 512 by 256 pixels, four levels, 32 KB of video memory.
  The CPU reaches it only through I/O: port `8000h + column * 256 + row`, where a column is four pixels.
  The leftmost pixel of a byte is in its two lowest bits.
  The CPU can read the video memory back.
* The keyboard sends a code when a key goes down and repeats it while the key is held.
  It sends nothing when a key goes up, and it sends one key at a time.
  The keypad sends codes F0h to F9h, which pass through the system to the game.
  The arrow keys send C1h to C4h, and the game takes them as the keypad 8, 2, 6 and 4.

## Time

The game runs in ticks of 90 ms, paced by timer 1 of the HD64180.
A tick reads the keys, moves the robots, checks the hits, and draws what changed.
A round lasts 60 seconds of 11 ticks.

## Drawing

The robots are line drawings.
A line is two pixels wide across: the game draws in pairs of pixels, so that x runs from 0 to 255 and a byte of video memory holds two pairs.
A line sets the bits of its pair in each byte it passes with `IN`, `OR` and `OUT`, and erases them with `AND`.
So a line can be erased without a copy of what was under it, and the other robot's lines stay.

To move a robot, the game erases and draws it again part by part: each part is erased and at once drawn in its new place, so that no part is gone for long.
Parts that did not change are left alone.
Drawing a robot takes most of a tick, so the robots take turns: one is drawn in even ticks and the other in odd ticks.
The rules still run for both in every tick.
When one robot moves close to the other, its erasing may cut the other's lines; the other is then drawn again in its next turn.

The ropes and the floor are mended after each robot moves, with `OR`, over the columns it used.

## The robots

A robot is a skeleton of 13 joints: hip, neck, the shoulders, elbows and hands, the knees and feet.
A pose gives the lean of the body and the angles of the limbs.
`//gen` works every pose out at build time and writes, for each part of each pose, the list of its points relative to the robot's place.
The game only adds the robot's place to each point and mirrors it when the robot faces left.

The parts are drawn in frames that follow the joints: the body between the hip and the neck, the head on the neck, a hand at the end of its forearm.
Every choice of the builder has its own picture in every pose: 4 heads with their ornaments, 4 hands, 3 kinds of legs and 3 bodies.
Pictures that come out the same are kept once.

A pose also records where its hand and foot reach and how high the robot is.
A hit is a hand or foot inside the other robot's body when the attack strikes.
So a duck passes under a punch, and a jump passes over a sweep, by the shape of the poses alone.

## Damage

A robot has 12 points of health.
A punch and a sweep take 1, a kick and a flying kick 2.
A sweep also knocks the robot down.
A block stops punches and kicks from the front, but not sweeps.

Parts fly off as the health falls: the ornament at 9, the back arm at 6, the front arm at 3, and the head at 0.
Every hit also shakes out a bolt or a spring.
Flying parts turn in eighths of a circle.
They bounce on the floor at most twice, each time to a third of the speed, and then lie there until the round ends.
So every part is still within four seconds.
A robot without its front arm cannot punch.

## The computer's robot

The computer decides every few ticks.
It blocks, ducks or jumps when the other robot starts an attack close by, walks in when it is far, and otherwise picks an attack at random.

## The texts

The font is 8 by 8 pixels and drawn by hand in `//gen`.
It has the Serbian Cyrillic capitals, the digits, some signs, and the Latin letters of the keys that Cyrillic lacks.
The texts are written in `//gen` in Cyrillic and turned into glyph codes for the game.
The title uses the same glyphs, each pixel drawn as a block 8 pixels wide and 5 rows high.
