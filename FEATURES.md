# Shrooms - Feature Roadmap

A comprehensive list of potential features and improvements for the Shrooms RTS game.

## 🎮 Core Gameplay Enhancements

### Building System
- [ ] **Building Upgrades** - Allow players to upgrade buildings to increase capacity/spawn rate
  - Level 1-3 upgrades with visual changes
  - Upgrade costs in units
  - Upgrade time/animation
- [ ] **More Building Types**
  - **Barracks** - Train stronger units
  - **Mine** - Generate resources over time
  - **Wall** - Defensive structure that doesn't produce units
  - **Portal** - Teleport units instantly to another portal
- [ ] **Building Conversion** - Convert building types (Village → Tower, etc.)
- [ ] **Building Health** - Buildings can be damaged and destroyed
- [ ] **Construction** - Build new structures on empty terrain

### Unit System
- [ ] **Unit Types** - Different unit classes with strengths/weaknesses
  - Warriors (strong attack, slow)
  - Scouts (weak, fast)
  - Defenders (strong defense, stationary)
- [ ] **Unit Upgrades** - Powered up units from forges
- [ ] **Unit Special Abilities** - Active abilities triggered by player
- [ ] **Formation System** - Units travel in formations
- [ ] **Unit Veterancy** - Units gain experience and become stronger
- [ ] **Individual Unit Rendering** - Show multiple small units instead of single circles

### Combat Mechanics
- [ ] **Attrition During Travel** - Units take damage while moving through enemy territory
- [ ] **Range Attacks** - Towers shoot at passing enemy units
- [ ] **Ambush Mechanics** - Hidden units can ambush travelers
- [ ] **Morale System** - Units fight better with higher morale
- [ ] **Combo Attacks** - Bonus damage when multiple groups arrive simultaneously
- [ ] **Counter System** - Rock-paper-scissors unit effectiveness

## 🤖 AI & Opponents

### AI Difficulty Levels
- [ ] **Easy AI** - Basic attack patterns, slow reaction
- [ ] **Medium AI** - Strategic building capture, defends key positions
- [ ] **Hard AI** - Advanced tactics, timing attacks, feints
- [ ] **Expert AI** - Perfect micro, optimal builds, adaptive strategy

### AI Behaviors
- [ ] **Aggressive AI** - Constant pressure and attacks
- [ ] **Defensive AI** - Focuses on fortification
- [ ] **Economic AI** - Builds many villages first
- [ ] **Rush AI** - Early all-in attacks
- [ ] **Adaptive AI** - Changes strategy based on player actions

### Multiple Opponents
- [ ] **2v1 Mode** - Player vs two AI opponents
- [ ] **Free-for-All** - 3-4 players all against each other
- [ ] **Team Battles** - 2v2, 3v3 with AI/human mix
- [ ] **AI Diplomacy** - AI players can ally or betray each other

## 🗺️ Maps & Levels

### Map Features
- [ ] **Terrain Types** - Grass, mountains, water, forest
  - Movement speed modifiers
  - Line-of-sight blockers
  - Strategic chokepoints
- [x] **Obstacles** - Rocks, trees that block paths ✅ IMPLEMENTED
- [x] **Pathfinding** - A* algorithm for navigating around obstacles ✅ IMPLEMENTED
- [ ] **Neutral Creatures** - Monsters guarding buildings
- [ ] **Dynamic Weather** - Rain, fog affecting visibility
- [ ] **Day/Night Cycle** - Affects unit effectiveness
- [ ] **Destructible Environment** - Trees, walls can be destroyed

### Campaign Mode
- [ ] **Story Campaign** - 10-20 missions with narrative
- [ ] **Tutorial Levels** - Teach mechanics progressively
- [ ] **Challenge Missions** - Special objectives (speed run, survive, etc.)
- [ ] **Boss Battles** - Unique enemy types with special mechanics
- [ ] **Unlockable Content** - New units, buildings, maps

### Map Types
- [ ] **Small Maps** - Quick 5-minute games
- [ ] **Large Maps** - Epic 30+ minute battles
- [ ] **Asymmetric Maps** - Different starting advantages
- [x] **Procedurally Generated Maps** - Random layout each game ✅ IMPLEMENTED
- [x] **Map Editor** - Let players create and share maps ✅ IMPLEMENTED

## 🎨 Visual & Audio

### Graphics
- [ ] **Particle Effects** - Explosions, smoke, sparkles
- [ ] **Screen Shake** - On building capture or large attacks
- [ ] **Animated Buildings** - Spinning forges, smoking towers
- [ ] **Unit Trails** - Glowing paths showing recent movement
- [ ] **Victory/Defeat Animations** - Celebration or destruction effects
- [ ] **Health Bars** - Visual representation of building strength
- [ ] **Mini-Map** - Overview of entire battlefield
- [ ] **Zoom Controls** - Zoom in/out on the action

### UI Improvements
- [ ] **Resource Counter** - Track multiple resource types
- [ ] **Building Info Panel** - Detailed stats on hover/select
- [ ] **Unit Counter** - Total units in play for each player
- [ ] **Hotkeys** - Keyboard shortcuts for commands
- [ ] **Command Queue** - Queue multiple unit movements
- [ ] **Replay System** - Watch previous games
- [ ] **Statistics Screen** - Post-game stats (units lost, buildings captured, etc.)

### Audio
- [ ] **Background Music** - Adaptive music that changes with game state
- [ ] **Sound Effects**
  - Unit movement sounds
  - Building capture sounds
  - Combat sounds (clash, explosions)
  - UI click sounds
  - Ambient environmental sounds
- [ ] **Voice Lines** - Unit acknowledgments and alerts
- [ ] **Victory/Defeat Themes** - Special music for end game

## 🌐 Multiplayer & Social

### Online Multiplayer
- [ ] **Local Multiplayer** - Hot seat or split screen
- [ ] **Online 1v1** - Matchmaking system
- [ ] **Online 2v2/3v3** - Team matches
- [ ] **Custom Lobbies** - Create private games with friends
- [ ] **Ranked Mode** - ELO/MMR system with leaderboards
- [ ] **Tournaments** - Bracket-style competitions

### Social Features
- [ ] **Friends List** - Add and invite friends
- [ ] **Chat System** - In-game messaging
- [ ] **Replays Sharing** - Share and watch replays
- [ ] **Achievements** - Unlock badges for accomplishments
- [ ] **Player Profiles** - Stats, history, customization
- [ ] **Clans/Guilds** - Team up with other players

## 🔧 Technical Improvements

### Performance
- [ ] **Spatial Partitioning** - Optimize collision detection
- [ ] **Object Pooling** - Reuse unit/particle objects
- [ ] **Level of Detail** - Simplify distant objects
- [ ] **Multi-threading** - Parallel AI calculation
- [ ] **Network Optimization** - Reduce latency for online play

### Save System
- [ ] **Save/Load Games** - Continue matches later
- [ ] **Auto-Save** - Periodic automatic saves
- [ ] **Cloud Saves** - Sync across devices
- [ ] **Campaign Progress** - Track completed missions

### Accessibility
- [ ] **Colorblind Modes** - Different color palettes
- [ ] **Adjustable Text Size** - Scale UI elements
- [ ] **Key Remapping** - Customize controls
- [ ] **Speed Controls** - Game speed adjustment (slow-mo, fast-forward)
- [ ] **Pause in Single Player** - Pause to plan
- [ ] **Tutorial Tooltips** - Contextual help

## 💰 Progression & Economy

### Resource System
- [ ] **Multiple Resources** - Gold, wood, stone
- [ ] **Resource Buildings** - Mines, lumber mills
- [ ] **Trading System** - Exchange resources
- [ ] **Resource-Based Upgrades** - Cost resources instead of just units

### Progression System
- [ ] **Player Levels** - Gain XP from matches
- [ ] **Skill Trees** - Unlock passive bonuses
- [ ] **Unlockable Factions** - Different races with unique units
- [ ] **Prestige System** - Reset for permanent bonuses
- [ ] **Daily Quests** - Challenges for rewards

### Cosmetics
- [ ] **Building Skins** - Different visual styles
- [ ] **Unit Skins** - Customized unit appearance
- [ ] **Emotes** - Express emotions during matches
- [ ] **Victory Poses** - Custom end-game animations

## 🎯 Game Modes

### Alternative Modes
- [ ] **Survival Mode** - Endless waves of enemies
- [ ] **King of the Hill** - Control central point
- [ ] **Capture the Flag** - Steal enemy flag and return it
- [ ] **Assassination** - Protect your king building
- [ ] **Economic Victory** - Reach resource goal first
- [ ] **Time Attack** - Complete objectives quickly
- [ ] **Puzzle Mode** - Pre-set scenarios with specific solutions

### Modifiers
- [ ] **Mutators** - Special rules (double speed, unlimited units, etc.)
- [ ] **Random Events** - Meteor strikes, bonuses, etc.
- [ ] **Fog of War** - Limited vision of battlefield
- [ ] **Permadeath** - Lost buildings don't respawn

## 🔮 Advanced Features

### Strategic Depth
- [ ] **Tech Tree** - Research new technologies
- [ ] **Hero Units** - Powerful unique characters with abilities
- [ ] **Special Powers** - Player-activated abilities (meteor strike, heal, etc.)
- [ ] **Diplomacy** - Alliances, trade agreements, declarations
- [ ] **Espionage** - Scouts reveal enemy positions
- [ ] **Supply Lines** - Buildings need connections to function

### Meta Features
- [ ] **Mod Support** - Allow community modifications
- [x] **Level Editor** - In-game map creation tools ✅ IMPLEMENTED
- [ ] **Scripting System** - Custom game logic
- [ ] **Workshop Integration** - Share and download content
- [ ] **API for Stats** - External tools can query game data

## 📱 Platform Expansion

### Mobile Support
- [ ] **Touch Controls** - Optimized for mobile
- [ ] **iOS Build** - Native iOS app
- [ ] **Android Build** - Native Android app
- [ ] **Cross-Platform Play** - Mobile vs desktop

### Console Ports
- [ ] **Controller Support** - Gamepad controls
- [ ] **Nintendo Switch Port**
- [ ] **Steam Deck Optimization**

## 🏆 Priority Levels

### High Priority (MVP++)
1. AI opponent behavior
2. More maps with varied layouts
3. Sound effects and music
4. Campaign mode (5-10 levels)
5. Save/load system

### Medium Priority (Version 2.0)
1. Building upgrades
2. Multiple unit types
3. Online multiplayer (1v1)
4. Achievement system
5. Map editor

### Low Priority (Future Versions)
1. Mobile ports
2. Advanced AI difficulty levels
3. Mod support
4. Esports/tournament features
5. VR support

---

*This document is a living roadmap. Features may be added, removed, or reprioritized based on development progress and community feedback.*
