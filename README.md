# Cosmic Gunk Pinball 3D

A slimy 3D-look space pinball game for Windows, written in Rust and inspired by the pinball game that came with Windows XP. All art and sound is original and generated in code, apart from the raw recordings for the demon voice.

![Cosmic Gunk Pinball 3D](docs/screenshot.png)

## Play

Download `CosmicGunkPinball3D.exe` from the [latest release](../../releases/latest) and double-click it. It is one file, with nothing to install.

Windows may say it "protected your PC", because the game is not signed by a registered publisher. Choose **More info**, then **Run anyway**.

## Build it yourself

Needs [Rust](https://rustup.rs). This builds the game and adds a desktop icon:

    powershell -ExecutionPolicy Bypass -File install.ps1

## Controls

| Action | Keys |
| --- | --- |
| Flippers | Z and / (or left/right arrows, or left/right Shift) |
| Plunger | Hold Space, then release |
| Nudge | X (right), . (left), Up arrow |
| New game | F2 (press twice during a game), or Enter / 1-4 for the number of players when no game is running |
| Pause | F3 |
| Full screen | F4 |
| Ball speed | - and + (60% to 150%, remembered) |
| Music / sound / demon voice | M / S / V |
| Gunknado | Enter skips it, G turns the spinning on or off (remembered) |

## Rules

- Three balls per player. A ball lost within 10 seconds of launch comes back once.
- **Skill shot:** drop the launched ball through the flashing re-entry lane.
- **Missions:** hit a mission target to choose one, then shoot the launch ramp to accept. Finish before the fuel runs out. Missions earn promotions, from Maggot to Cosmic Gunk God.
- **Lanes:** completing the re-entry or launch lanes upgrades the matching bumpers.
- **Drop targets:** clear all three to raise the field multiplier (2x, 3x, 5x, 10x).
- **Hazard targets:** hit all three to restore both outlane kickbacks.
- **Hyperspace chute:** repeat shots give points, the jackpot, a center post, the gravity well, then an extra ball.
- **Medal targets:** the third full set gives an extra ball. So does reaching 5,000,000 points.
- **The tongue:** it lives in the drain and eats balls that fall in. Smash enough eyeball bumpers to fill the TONGUE meter and it flings your next ball back instead.
- **Gunknado:** a promotion, the hyperspace jackpot or a gravity well dive can set one off for 50,000 points. The ball waits until it is over, and ball save comes on.
- **Tilt:** nudge too much and you lose the flippers, the mission and the end-of-ball bonus.

High scores are saved in `%APPDATA%\CosmicGunkPinball3D\scores.txt`.

## Code

- `src/table.rs`: table geometry
- `src/sim.rs`: ball physics, rules, missions, autopilot, tests
- `src/render.rs`, `src/paint.rs`: 3D view, side panel, generated artwork
- `src/audio.rs`: synthesized sound and music
- `src/voice.rs`: the demon voice; `assets/voice/record.ps1` records its raw lines with Windows speech

`cargo test` includes 40 full games played by the autopilot.
