# Shrooms

A real-time strategy game inspired by Mushroom Wars, built with Rust and macroquad. Runs both natively and in web browsers!

## Quick Start

### Run in Web Browser
```bash
./run_web.sh
```
Then open http://localhost:8000 in your browser.

### Run Native Desktop Version
```bash
./run_native.sh
```

## How to Play

**Objective:** Capture all enemy buildings!

**Controls:**
- **Click & Drag:** Click on your building (blue), hold, and drag to target building to send 50% of units
- **Press 'R':** Regenerate the map with a new random layout
- **Press 'E':** Enter/exit Map Editor mode

**Building Types:**
- **Village** (circle): Fast unit spawning, medium capacity
- **Tower** (rectangle): Slow spawning, high capacity, defensive
- **Forge** (triangle): Medium spawning, low capacity

**Strategy:**
- Buildings continuously spawn units (only when owned by a player)
- Send units to capture neutral (gray) or enemy (red) buildings
- Attack with more units than the target has to capture it
- Reinforce your buildings by sending units to them
- **Intelligent pathfinding!** Units automatically navigate around obstacles to reach their destination

## Game Mechanics

- **Unit Spawning:** Buildings generate units over time (rate depends on type)
- **Capture:** When attacking units outnumber defenders, the building is captured
- **Reinforcement:** Send units to friendly buildings to boost their defenses
- **Max Capacity:** Each building type has a unit limit
- **Procedurally Generated Maps:** Each map is randomly generated with unique building and obstacle placement
  - Press 'R' to generate a new map with a different seed
  - Current seed displayed in top-right corner
- **A* Pathfinding:** Units automatically find the shortest route around obstacles
  - **Green "Direct"** - Clear line of sight
  - **Yellow "Detour"** - Path goes around obstacles
  - **Red "NO PATH"** - Target is unreachable
- **Visual Waypoints:** See the exact path units will follow before committing

## Map Editor

Press **'E'** to enter the built-in Map Editor and create your own custom maps!

**Editor Controls:**
- **[1]** - Place Village (Blue)
- **[2]** - Place Tower (Blue)
- **[3]** - Place Forge (Blue)
- **[4]** - Place Rock obstacle
- **[5]** - Place Tree obstacle
- **[6]** - Delete mode (click entities to remove)
- **[O]** - Cycle building owner (Blue → Red → Neutral)
- **[S]** - Save map to `custom_map.json`
- **[L]** - Load map from `custom_map.json`
- **[C]** - Clear all entities from map
- **[E]** - Exit editor and return to game

**Editor Features:**
- Visual preview of placement at cursor
- Automatic collision detection (prevents placing too close)
- Highlighted delete targets
- Save/load maps as JSON files for sharing

## Manual Build

### Native
```bash
cargo run --release
```

### WebAssembly
```bash
source "$HOME/.cargo/env"
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/shrooms.wasm .
python3 -m http.server 8000
```

## Features

- ✅ Three building types with unique properties
- ✅ Automatic unit spawning
- ✅ Capture mechanics
- ✅ **Animated unit movement with waypoints**
- ✅ **Obstacles that block paths** (rocks and trees)
- ✅ **A* pathfinding algorithm** - units navigate around obstacles automatically
- ✅ **Visual path preview** showing the exact route (direct/detour/no path)
- ✅ **Procedurally generated maps** - random layouts with unique seeds
- ✅ **Built-in Map Editor** - create, save, and load custom maps
- ✅ Player vs AI (red opponent)
- ✅ Simple click-based controls
- ✅ Runs in browser and desktop

## Future Improvements

For a comprehensive list of potential features and improvements, see [FEATURES.md](FEATURES.md).

**High Priority Next Steps:**
- [ ] AI opponent behavior (make the red player actually play)
- [ ] Sound effects and background music
- [ ] More maps with different layouts
- [ ] Campaign mode with progressive difficulty
- [ ] Building upgrade system

**Also Coming Soon:**
- [ ] Multiple unit types (warriors, scouts, defenders)
- [ ] Online multiplayer
- [ ] Map editor
- [ ] Achievement system
