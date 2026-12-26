# Horizon Seed Map Mod

The biome and structure map of your world, inside Horizon. Press **U**, click a structure, and a compass takes you there.

![The map in game](docs/en/map.jpg)

[**Download the latest version**](../../releases/latest)

- **Three dimensions**: Overworld (surface and caves), Nether, End.
- **Infinite map**: it is computed as you move and zoom.
- **Structures**: villages, strongholds, ancient cities, trial chambers, mansions, monuments, fortresses, bastions, end cities, and more. Show or hide each type.
- **Go there**: left-click a structure to get its coordinates, the distance and a Minecraft compass at the top of your screen.
- **Done with it**: right-click a structure to put a green tick on it.
- **You on the map**: your skin's head, with the direction you are looking in.
- **Saved per world**: your destination and your ticks are still there next time.
- **English and French**: it follows the language of your game.

## Finding a village

Pick it on the map, close the map, follow the compass.

| 300 blocks away | Almost there |
|---|---|
| ![Compass pointing to a village 300 blocks away](docs/en/guide-far.jpg) | ![The village, where the map said it was](docs/en/guide-close.jpg) |

If you go through a Nether portal on the way, the coordinates are converted for you.

## Screenshots

| | Biomes | Structures |
|---|---|---|
| **Overworld** | ![Overworld biomes](docs/en/overworld-biomes.jpg) | ![Overworld structures](docs/en/overworld-structures.jpg) |
| **Nether** | ![Nether biomes](docs/en/nether-biomes.jpg) | ![Nether structures](docs/en/nether-structures.jpg) |
| **End** | ![End biomes](docs/en/end-biomes.jpg) | ![End structures](docs/en/end-structures.jpg) |

<details>
<summary>🇫🇷 Screenshots in French</summary>

| | Biomes | Structures |
|---|---|---|
| **Overworld** | ![Biomes de l'Overworld](docs/fr/overworld-biomes.jpg) | ![Structures de l'Overworld](docs/fr/overworld-structures.jpg) |
| **Nether** | ![Biomes du Nether](docs/fr/nether-biomes.jpg) | ![Structures du Nether](docs/fr/nether-structures.jpg) |
| **End** | ![Biomes de l'End](docs/fr/end-biomes.jpg) | ![Structures de l'End](docs/fr/end-structures.jpg) |

</details>

## Install

1. Download `seed_map.hmod` from the [latest release](../../releases/latest).
2. Put it in `%APPDATA%\horizon\horizon-mods`.
3. Start Horizon and turn on Seed Map in Options > Mods.

Made for Minecraft 26.4.1 (Horizon nightly 2026-12-25).

## Controls

| | |
|---|---|
| **U** | Open or close the map. Change the key in Options > Controls. |
| **Drag** or **arrow keys** | Move |
| **Mouse wheel** | Zoom |
| **Left-click** a structure | Go there. Click again to stop. |
| **Right-click** a structure | Mark it as done. Click again to undo. |

In your own world the seed is read automatically. On a server, the map asks you to type it, unless the server has the mod and you are an operator.

## How accurate is it?

I compared it with the game's `/locate` command on a 26.4.1 test world: 31 of 33 structures and 23 of 24 biomes matched.

End cities are the exception. About half of the ones on the map do not exist in the game, because the mod does not compute the exact height of the islands. The map tells you when you hover over one.

The compass gives you X and Z, not the height. For an ancient city or trial chambers, you still have to dig.

## Without launching the game

[Horizon Seed Map](https://github.com/AaronL2L/horizon-seed-map) is the same map as a Windows app, for any seed.

## Building

With the Horizon mod SDK:

```
cargo horizon-mod build --wasm
```

The mod ends up in `target/horizon-mod/seed_map.hmod`.

## License

MIT. Minecraft is a trademark of Mojang. This project is not affiliated with Mojang or with the Horizon team.
