use macroquad::prelude::*;
use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;
use std::fs;
use ::rand::{Rng, SeedableRng};
use ::rand::rngs::StdRng;
use serde::{Deserialize, Serialize};

const UNIT_SPEED: f32 = 100.0; // pixels per second
const PATHFINDING_STEP: f32 = 30.0; // Grid size for pathfinding
const MAP_WIDTH: f32 = 800.0;
const MAP_HEIGHT: f32 = 800.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Player {
    Player1,
    Player2,
    Neutral,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
enum ObstacleType {
    Rock,
    Tree,
}

// Helper for serializing Vec2
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct SerializableVec2 {
    x: f32,
    y: f32,
}

impl From<Vec2> for SerializableVec2 {
    fn from(v: Vec2) -> Self {
        SerializableVec2 { x: v.x, y: v.y }
    }
}

impl From<SerializableVec2> for Vec2 {
    fn from(v: SerializableVec2) -> Self {
        vec2(v.x, v.y)
    }
}

#[derive(Debug, Clone)]
struct Obstacle {
    position: Vec2,
    obstacle_type: ObstacleType,
    radius: f32,
}

impl Obstacle {
    fn new(position: Vec2, obstacle_type: ObstacleType) -> Self {
        let radius = match obstacle_type {
            ObstacleType::Rock => 20.0,
            ObstacleType::Tree => 15.0,
        };
        Obstacle {
            position,
            obstacle_type,
            radius,
        }
    }

    fn draw(&self) {
        match self.obstacle_type {
            ObstacleType::Rock => {
                // Draw a gray rock
                draw_circle(self.position.x, self.position.y, self.radius, DARKGRAY);
                draw_circle(self.position.x - 5.0, self.position.y - 3.0, 8.0, GRAY);
                draw_circle(self.position.x + 4.0, self.position.y + 2.0, 6.0, LIGHTGRAY);
            }
            ObstacleType::Tree => {
                // Draw a tree (brown trunk + green top)
                draw_circle(self.position.x, self.position.y + 3.0, 4.0, BROWN);
                draw_circle(self.position.x, self.position.y - 5.0, self.radius, DARKGREEN);
                draw_circle(self.position.x - 5.0, self.position.y - 3.0, 8.0, GREEN);
                draw_circle(self.position.x + 5.0, self.position.y - 3.0, 8.0, GREEN);
            }
        }
    }

    // Check if a line from p1 to p2 intersects this obstacle
    fn blocks_path(&self, from: Vec2, to: Vec2) -> bool {
        // Distance from point to line segment
        let line_vec = to - from;
        let point_vec = self.position - from;

        let line_len_sq = line_vec.length_squared();
        if line_len_sq == 0.0 {
            return false;
        }

        let t = (point_vec.dot(line_vec) / line_len_sq).clamp(0.0, 1.0);
        let projection = from + line_vec * t;
        let distance = self.position.distance(projection);

        distance < self.radius
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
enum BuildingType {
    Village,  // Spawns units faster
    Tower,    // Defensive structure
    Forge,    // Powers up units
}

#[derive(Debug, Clone)]
struct Building {
    position: Vec2,
    owner: Player,
    building_type: BuildingType,
    unit_count: i32,
    max_units: i32,
    spawn_rate: f32,
    spawn_timer: f32,
}

impl Building {
    fn new(position: Vec2, owner: Player, building_type: BuildingType) -> Self {
        let (max_units, spawn_rate) = match building_type {
            BuildingType::Village => (100, 1.0),  // Fast spawning
            BuildingType::Tower => (200, 2.0),    // Slow spawning, high capacity
            BuildingType::Forge => (50, 1.5),     // Medium
        };

        Building {
            position,
            owner,
            building_type,
            unit_count: if owner == Player::Neutral { 20 } else { 50 },
            max_units,
            spawn_rate,
            spawn_timer: 0.0,
        }
    }

    fn update(&mut self, delta: f32) {
        // Only spawn units if owned by a player and not at max capacity
        if self.owner != Player::Neutral && self.unit_count < self.max_units {
            self.spawn_timer += delta;
            if self.spawn_timer >= self.spawn_rate {
                self.spawn_timer = 0.0;
                self.unit_count += 1;
            }
        }
    }

    fn get_color(&self) -> Color {
        match self.owner {
            Player::Player1 => BLUE,
            Player::Player2 => RED,
            Player::Neutral => GRAY,
        }
    }

    fn get_radius(&self) -> f32 {
        match self.building_type {
            BuildingType::Village => 30.0,
            BuildingType::Tower => 35.0,
            BuildingType::Forge => 25.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PathNode {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct AStarNode {
    pos: PathNode,
    g_cost: i32, // Distance from start
    h_cost: i32, // Heuristic distance to goal
}

impl AStarNode {
    fn f_cost(&self) -> i32 {
        self.g_cost + self.h_cost
    }
}

impl Eq for AStarNode {}

impl Ord for AStarNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f_cost().cmp(&self.f_cost())
    }
}

impl PartialOrd for AStarNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone)]
struct TravelingUnits {
    position: Vec2,
    waypoints: Vec<Vec2>,
    current_waypoint: usize,
    target_idx: usize,
    owner: Player,
    unit_count: i32,
}

impl TravelingUnits {
    fn new(waypoints: Vec<Vec2>, target_idx: usize, owner: Player, unit_count: i32) -> Self {
        let position = waypoints.first().copied().unwrap_or(Vec2::ZERO);
        TravelingUnits {
            position,
            waypoints,
            current_waypoint: 0,
            target_idx,
            owner,
            unit_count,
        }
    }

    fn update(&mut self, delta: f32) -> bool {
        if self.current_waypoint >= self.waypoints.len() - 1 {
            return true; // Arrived at final destination
        }

        let target = self.waypoints[self.current_waypoint + 1];
        let direction = (target - self.position).normalize_or_zero();
        let movement = direction * UNIT_SPEED * delta;

        let distance_to_target = self.position.distance(target);

        if movement.length() >= distance_to_target {
            // Reached this waypoint
            self.current_waypoint += 1;
            self.position = target;

            if self.current_waypoint >= self.waypoints.len() - 1 {
                return true; // Reached final destination
            }
        } else {
            self.position += movement;
        }

        false
    }
}

// Serializable versions for save/load
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SerializableBuilding {
    position: SerializableVec2,
    owner: Player,
    building_type: BuildingType,
    unit_count: i32,
}

impl From<&Building> for SerializableBuilding {
    fn from(b: &Building) -> Self {
        SerializableBuilding {
            position: b.position.into(),
            owner: b.owner,
            building_type: b.building_type,
            unit_count: b.unit_count,
        }
    }
}

impl From<SerializableBuilding> for Building {
    fn from(sb: SerializableBuilding) -> Self {
        Building::new(sb.position.into(), sb.owner, sb.building_type)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SerializableObstacle {
    position: SerializableVec2,
    obstacle_type: ObstacleType,
}

impl From<&Obstacle> for SerializableObstacle {
    fn from(o: &Obstacle) -> Self {
        SerializableObstacle {
            position: o.position.into(),
            obstacle_type: o.obstacle_type,
        }
    }
}

impl From<SerializableObstacle> for Obstacle {
    fn from(so: SerializableObstacle) -> Self {
        Obstacle::new(so.position.into(), so.obstacle_type)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SavedMap {
    buildings: Vec<SerializableBuilding>,
    obstacles: Vec<SerializableObstacle>,
}

struct MapGenerator {
    seed: u64,
    rng: StdRng,
}

impl MapGenerator {
    fn new(seed: u64) -> Self {
        let rng = StdRng::seed_from_u64(seed);
        MapGenerator { seed, rng }
    }

    fn generate(&mut self) -> (Vec<Building>, Vec<Obstacle>) {
        let mut buildings = Vec::new();
        let mut obstacles = Vec::new();

        // Player 1 starting position (left side)
        let p1_x = 150.0;
        let p1_y = MAP_HEIGHT / 2.0;
        buildings.push(Building::new(
            vec2(p1_x, p1_y),
            Player::Player1,
            BuildingType::Village,
        ));

        // Player 2 starting position (right side, symmetrical)
        let p2_x = MAP_WIDTH - 150.0;
        let p2_y = MAP_HEIGHT / 2.0;
        buildings.push(Building::new(
            vec2(p2_x, p2_y),
            Player::Player2,
            BuildingType::Village,
        ));

        // Generate neutral buildings (5-8 random)
        let num_neutrals = self.rng.gen_range(5..=8);
        for _ in 0..num_neutrals {
            let building_type = match self.rng.gen_range(0..3) {
                0 => BuildingType::Village,
                1 => BuildingType::Tower,
                _ => BuildingType::Forge,
            };

            if let Some(pos) = self.find_valid_building_position(&buildings, &obstacles) {
                buildings.push(Building::new(pos, Player::Neutral, building_type));
            }
        }

        // Generate obstacles (10-15 random)
        let num_obstacles = self.rng.gen_range(10..=15);
        for _ in 0..num_obstacles {
            let obstacle_type = if self.rng.gen_bool(0.5) {
                ObstacleType::Rock
            } else {
                ObstacleType::Tree
            };

            if let Some(pos) = self.find_valid_obstacle_position(&buildings, &obstacles) {
                obstacles.push(Obstacle::new(pos, obstacle_type));
            }
        }

        (buildings, obstacles)
    }

    fn find_valid_building_position(
        &mut self,
        existing_buildings: &[Building],
        existing_obstacles: &[Obstacle],
    ) -> Option<Vec2> {
        // Try up to 100 times to find a valid position
        for _ in 0..100 {
            let x = self.rng.gen_range(100.0..(MAP_WIDTH - 100.0));
            let y = self.rng.gen_range(100.0..(MAP_HEIGHT - 100.0));
            let pos = vec2(x, y);

            // Check minimum distance from other buildings
            let too_close_to_building = existing_buildings.iter().any(|b| {
                b.position.distance(pos) < 120.0 // Minimum spacing
            });

            // Check distance from obstacles
            let too_close_to_obstacle = existing_obstacles.iter().any(|o| {
                o.position.distance(pos) < 60.0
            });

            if !too_close_to_building && !too_close_to_obstacle {
                return Some(pos);
            }
        }

        None
    }

    fn find_valid_obstacle_position(
        &mut self,
        existing_buildings: &[Building],
        existing_obstacles: &[Obstacle],
    ) -> Option<Vec2> {
        for _ in 0..100 {
            let x = self.rng.gen_range(50.0..(MAP_WIDTH - 50.0));
            let y = self.rng.gen_range(50.0..(MAP_HEIGHT - 50.0));
            let pos = vec2(x, y);

            // Don't place too close to buildings
            let too_close_to_building = existing_buildings.iter().any(|b| {
                b.position.distance(pos) < 80.0
            });

            // Allow some clustering but not total overlap
            let too_close_to_obstacle = existing_obstacles.iter().any(|o| {
                o.position.distance(pos) < 30.0
            });

            if !too_close_to_building && !too_close_to_obstacle {
                return Some(pos);
            }
        }

        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum EditorTool {
    PlaceBuilding(BuildingType, Player),
    PlaceObstacle(ObstacleType),
    Delete,
}

struct EditorState {
    active: bool,
    current_tool: EditorTool,
    hovered_entity: Option<HoveredEntity>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum HoveredEntity {
    Building(usize),
    Obstacle(usize),
}

impl EditorState {
    fn new() -> Self {
        EditorState {
            active: false,
            current_tool: EditorTool::PlaceBuilding(BuildingType::Village, Player::Player1),
            hovered_entity: None,
        }
    }

    fn get_tool_name(&self) -> String {
        match self.current_tool {
            EditorTool::PlaceBuilding(bt, owner) => {
                let building = match bt {
                    BuildingType::Village => "Village",
                    BuildingType::Tower => "Tower",
                    BuildingType::Forge => "Forge",
                };
                let owner_str = match owner {
                    Player::Player1 => "Blue",
                    Player::Player2 => "Red",
                    Player::Neutral => "Neutral",
                };
                format!("{} ({})", building, owner_str)
            }
            EditorTool::PlaceObstacle(ot) => {
                match ot {
                    ObstacleType::Rock => "Rock".to_string(),
                    ObstacleType::Tree => "Tree".to_string(),
                }
            }
            EditorTool::Delete => "Delete".to_string(),
        }
    }
}

struct GameState {
    buildings: Vec<Building>,
    selected_building: Option<usize>,
    dragging_from: Option<usize>,
    traveling_units: Vec<TravelingUnits>,
    obstacles: Vec<Obstacle>,
    map_seed: u64,
    editor: EditorState,
}

impl GameState {
    fn new() -> Self {
        Self::new_with_seed(0)
    }

    fn new_with_seed(seed: u64) -> Self {
        let mut generator = MapGenerator::new(seed);
        let (buildings, obstacles) = generator.generate();

        GameState {
            buildings,
            selected_building: None,
            dragging_from: None,
            traveling_units: Vec::new(),
            obstacles,
            map_seed: seed,
            editor: EditorState::new(),
        }
    }

    fn regenerate_map(&mut self) {
        // Generate new map with incremented seed
        self.map_seed += 1;
        let mut generator = MapGenerator::new(self.map_seed);
        let (buildings, obstacles) = generator.generate();

        self.buildings = buildings;
        self.obstacles = obstacles;
        self.selected_building = None;
        self.dragging_from = None;
        self.traveling_units.clear();
    }

    fn save_map(&self, filename: &str) -> Result<(), String> {
        let saved_map = SavedMap {
            buildings: self.buildings.iter().map(|b| b.into()).collect(),
            obstacles: self.obstacles.iter().map(|o| o.into()).collect(),
        };

        let json = serde_json::to_string_pretty(&saved_map)
            .map_err(|e| format!("Failed to serialize map: {}", e))?;

        fs::write(filename, json)
            .map_err(|e| format!("Failed to write file: {}", e))?;

        Ok(())
    }

    fn load_map(&mut self, filename: &str) -> Result<(), String> {
        let json = fs::read_to_string(filename)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        let saved_map: SavedMap = serde_json::from_str(&json)
            .map_err(|e| format!("Failed to deserialize map: {}", e))?;

        self.buildings = saved_map.buildings.into_iter().map(|sb| sb.into()).collect();
        self.obstacles = saved_map.obstacles.into_iter().map(|so| so.into()).collect();
        self.selected_building = None;
        self.dragging_from = None;
        self.traveling_units.clear();

        Ok(())
    }

    fn update(&mut self, delta: f32) {
        // Update buildings
        for building in &mut self.buildings {
            building.update(delta);
        }

        // Update traveling units and check for arrivals
        let mut arrived_units = Vec::new();
        self.traveling_units.retain_mut(|unit_group| {
            let arrived = unit_group.update(delta);

            if arrived {
                arrived_units.push((unit_group.target_idx, unit_group.owner, unit_group.unit_count));
                false // Remove from traveling_units
            } else {
                true // Keep in traveling_units
            }
        });

        // Apply arrived units to target buildings
        for (target_idx, attacking_owner, unit_count) in arrived_units {
            let target = &mut self.buildings[target_idx];

            if target.owner == attacking_owner {
                // Reinforce friendly building
                target.unit_count = (target.unit_count + unit_count).min(target.max_units);
            } else {
                // Attack enemy/neutral building
                target.unit_count -= unit_count;
                if target.unit_count < 0 {
                    // Capture!
                    target.owner = attacking_owner;
                    target.unit_count = -target.unit_count;
                }
            }
        }
    }

    fn handle_input(&mut self) {
        let mouse_pos = vec2(mouse_position().0, mouse_position().1);

        // Toggle editor mode with 'E' key
        if is_key_pressed(KeyCode::E) {
            self.editor.active = !self.editor.active;
            self.selected_building = None;
            self.dragging_from = None;
        }

        // Editor mode inputs
        if self.editor.active {
            self.handle_editor_input(mouse_pos);
            return;
        }

        // Game mode inputs
        // Keyboard input - regenerate map with 'R' key
        if is_key_pressed(KeyCode::R) {
            self.regenerate_map();
        }

        // Mouse button pressed - start dragging from a building
        if is_mouse_button_pressed(MouseButton::Left) {
            self.dragging_from = None;
            self.selected_building = None;

            for (i, building) in self.buildings.iter().enumerate() {
                let dist = mouse_pos.distance(building.position);
                if dist < building.get_radius() && building.owner == Player::Player1 {
                    self.dragging_from = Some(i);
                    self.selected_building = Some(i);
                    break;
                }
            }
        }

        // Mouse button released - complete the drag
        if is_mouse_button_released(MouseButton::Left) {
            if let Some(from_idx) = self.dragging_from {
                // Find target building where mouse was released
                for (i, building) in self.buildings.iter().enumerate() {
                    if i != from_idx {
                        let dist = mouse_pos.distance(building.position);
                        if dist < building.get_radius() {
                            self.send_units(from_idx, i);
                            break;
                        }
                    }
                }
            }
            self.dragging_from = None;
        }
    }

    fn handle_editor_input(&mut self, mouse_pos: Vec2) {
        // Tool selection with number keys
        if is_key_pressed(KeyCode::Key1) {
            self.editor.current_tool = EditorTool::PlaceBuilding(BuildingType::Village, Player::Player1);
        }
        if is_key_pressed(KeyCode::Key2) {
            self.editor.current_tool = EditorTool::PlaceBuilding(BuildingType::Tower, Player::Player1);
        }
        if is_key_pressed(KeyCode::Key3) {
            self.editor.current_tool = EditorTool::PlaceBuilding(BuildingType::Forge, Player::Player1);
        }
        if is_key_pressed(KeyCode::Key4) {
            self.editor.current_tool = EditorTool::PlaceObstacle(ObstacleType::Rock);
        }
        if is_key_pressed(KeyCode::Key5) {
            self.editor.current_tool = EditorTool::PlaceObstacle(ObstacleType::Tree);
        }
        if is_key_pressed(KeyCode::Key6) {
            self.editor.current_tool = EditorTool::Delete;
        }

        // Cycle building owner with 'O' key
        if is_key_pressed(KeyCode::O) {
            if let EditorTool::PlaceBuilding(bt, owner) = self.editor.current_tool {
                let new_owner = match owner {
                    Player::Player1 => Player::Player2,
                    Player::Player2 => Player::Neutral,
                    Player::Neutral => Player::Player1,
                };
                self.editor.current_tool = EditorTool::PlaceBuilding(bt, new_owner);
            }
        }

        // Save map with 'S' key
        if is_key_pressed(KeyCode::S) {
            match self.save_map("custom_map.json") {
                Ok(_) => println!("Map saved to custom_map.json"),
                Err(e) => println!("Failed to save map: {}", e),
            }
        }

        // Load map with 'L' key
        if is_key_pressed(KeyCode::L) {
            match self.load_map("custom_map.json") {
                Ok(_) => println!("Map loaded from custom_map.json"),
                Err(e) => println!("Failed to load map: {}", e),
            }
        }

        // Clear map with 'C' key
        if is_key_pressed(KeyCode::C) {
            self.buildings.clear();
            self.obstacles.clear();
            self.traveling_units.clear();
        }

        // Update hovered entity
        self.editor.hovered_entity = None;
        for (i, building) in self.buildings.iter().enumerate() {
            let dist = mouse_pos.distance(building.position);
            if dist < building.get_radius() {
                self.editor.hovered_entity = Some(HoveredEntity::Building(i));
                break;
            }
        }
        if self.editor.hovered_entity.is_none() {
            for (i, obstacle) in self.obstacles.iter().enumerate() {
                let dist = mouse_pos.distance(obstacle.position);
                if dist < obstacle.radius {
                    self.editor.hovered_entity = Some(HoveredEntity::Obstacle(i));
                    break;
                }
            }
        }

        // Place/delete on left click
        if is_mouse_button_pressed(MouseButton::Left) {
            match self.editor.current_tool {
                EditorTool::PlaceBuilding(bt, owner) => {
                    // Check if not too close to existing entities
                    let too_close = self.buildings.iter().any(|b| b.position.distance(mouse_pos) < 80.0)
                        || self.obstacles.iter().any(|o| o.position.distance(mouse_pos) < 60.0);

                    if !too_close {
                        self.buildings.push(Building::new(mouse_pos, owner, bt));
                    }
                }
                EditorTool::PlaceObstacle(ot) => {
                    // Check if not too close to buildings
                    let too_close = self.buildings.iter().any(|b| b.position.distance(mouse_pos) < 60.0);

                    if !too_close {
                        self.obstacles.push(Obstacle::new(mouse_pos, ot));
                    }
                }
                EditorTool::Delete => {
                    if let Some(hovered) = self.editor.hovered_entity {
                        match hovered {
                            HoveredEntity::Building(idx) => {
                                if idx < self.buildings.len() {
                                    self.buildings.remove(idx);
                                }
                            }
                            HoveredEntity::Obstacle(idx) => {
                                if idx < self.obstacles.len() {
                                    self.obstacles.remove(idx);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn send_units(&mut self, from_idx: usize, to_idx: usize) {
        let units_to_send = self.buildings[from_idx].unit_count / 2;

        if units_to_send > 0 {
            let from_pos = self.buildings[from_idx].position;
            let to_pos = self.buildings[to_idx].position;
            let owner = self.buildings[from_idx].owner;

            // Try to find a path (direct or around obstacles)
            let waypoints = self.find_path(from_pos, to_pos);

            if waypoints.is_empty() {
                // No path found
                return;
            }

            // Deduct units from source building
            self.buildings[from_idx].unit_count -= units_to_send;

            // Create traveling unit group with waypoints
            let traveling = TravelingUnits::new(waypoints, to_idx, owner, units_to_send);
            self.traveling_units.push(traveling);
        }
    }

    fn find_path(&self, start: Vec2, goal: Vec2) -> Vec<Vec2> {
        // Check if direct path is clear
        let direct_blocked = self.obstacles.iter().any(|obstacle| {
            obstacle.blocks_path(start, goal)
        });

        if !direct_blocked {
            // Direct path is clear
            return vec![start, goal];
        }

        // Use A* to find path around obstacles
        self.a_star_pathfind(start, goal)
    }

    fn a_star_pathfind(&self, start: Vec2, goal: Vec2) -> Vec<Vec2> {
        let start_node = PathNode {
            x: (start.x / PATHFINDING_STEP) as i32,
            y: (start.y / PATHFINDING_STEP) as i32,
        };
        let goal_node = PathNode {
            x: (goal.x / PATHFINDING_STEP) as i32,
            y: (goal.y / PATHFINDING_STEP) as i32,
        };

        let mut open_set = BinaryHeap::new();
        let mut came_from: HashMap<PathNode, PathNode> = HashMap::new();
        let mut g_score: HashMap<PathNode, i32> = HashMap::new();

        g_score.insert(start_node, 0);
        open_set.push(AStarNode {
            pos: start_node,
            g_cost: 0,
            h_cost: Self::heuristic(start_node, goal_node),
        });

        while let Some(current) = open_set.pop() {
            if current.pos == goal_node {
                // Reconstruct path
                return self.reconstruct_path(came_from, current.pos, start, goal);
            }

            let current_g = *g_score.get(&current.pos).unwrap_or(&i32::MAX);

            // Check 8 neighbors
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }

                    let neighbor = PathNode {
                        x: current.pos.x + dx,
                        y: current.pos.y + dy,
                    };

                    let neighbor_world = vec2(
                        neighbor.x as f32 * PATHFINDING_STEP,
                        neighbor.y as f32 * PATHFINDING_STEP,
                    );

                    // Check if this position collides with any obstacle
                    let collides = self.obstacles.iter().any(|obstacle| {
                        obstacle.position.distance(neighbor_world) < obstacle.radius + 10.0
                    });

                    if collides {
                        continue;
                    }

                    let tentative_g = current_g + if dx.abs() + dy.abs() == 2 { 14 } else { 10 }; // Diagonal cost 14, straight cost 10

                    let neighbor_g = *g_score.get(&neighbor).unwrap_or(&i32::MAX);

                    if tentative_g < neighbor_g {
                        came_from.insert(neighbor, current.pos);
                        g_score.insert(neighbor, tentative_g);
                        open_set.push(AStarNode {
                            pos: neighbor,
                            g_cost: tentative_g,
                            h_cost: Self::heuristic(neighbor, goal_node),
                        });
                    }
                }
            }
        }

        // No path found
        vec![]
    }

    fn heuristic(a: PathNode, b: PathNode) -> i32 {
        let dx = (a.x - b.x).abs();
        let dy = (a.y - b.y).abs();
        10 * (dx + dy)
    }

    fn reconstruct_path(&self, came_from: HashMap<PathNode, PathNode>, mut current: PathNode, start: Vec2, goal: Vec2) -> Vec<Vec2> {
        let mut path = vec![goal];

        while let Some(&prev) = came_from.get(&current) {
            let world_pos = vec2(
                current.x as f32 * PATHFINDING_STEP,
                current.y as f32 * PATHFINDING_STEP,
            );
            path.push(world_pos);
            current = prev;
        }

        path.push(start);
        path.reverse();
        path
    }

    fn is_path_blocked(&self, from_idx: usize, to_idx: usize) -> bool {
        let from_pos = self.buildings[from_idx].position;
        let to_pos = self.buildings[to_idx].position;

        self.obstacles.iter().any(|obstacle| {
            obstacle.blocks_path(from_pos, to_pos)
        })
    }

    fn draw(&self) {
        // Draw obstacles first (behind everything)
        for obstacle in &self.obstacles {
            obstacle.draw();
        }

        // Draw traveling units
        for unit_group in &self.traveling_units {
            let color = match unit_group.owner {
                Player::Player1 => BLUE,
                Player::Player2 => RED,
                Player::Neutral => GRAY,
            };

            // Draw the full path (waypoints)
            for i in 0..unit_group.waypoints.len() - 1 {
                let start = unit_group.waypoints[i];
                let end = unit_group.waypoints[i + 1];

                let alpha = if i <= unit_group.current_waypoint { 0.7 } else { 0.3 };
                draw_line(
                    start.x,
                    start.y,
                    end.x,
                    end.y,
                    2.0,
                    Color::new(color.r, color.g, color.b, alpha),
                );
            }

            // Draw waypoint dots
            for (i, waypoint) in unit_group.waypoints.iter().enumerate() {
                if i > 0 && i < unit_group.waypoints.len() - 1 {
                    let alpha = if i <= unit_group.current_waypoint { 0.8 } else { 0.4 };
                    draw_circle(waypoint.x, waypoint.y, 3.0, Color::new(color.r, color.g, color.b, alpha));
                }
            }

            // Draw the traveling unit group as a moving circle
            draw_circle(unit_group.position.x, unit_group.position.y, 8.0, color);

            // Draw unit count on the traveling group
            let text = format!("{}", unit_group.unit_count);
            let text_size = measure_text(&text, None, 16, 1.0);
            draw_text(
                &text,
                unit_group.position.x - text_size.width / 2.0,
                unit_group.position.y + 4.0,
                16.0,
                WHITE,
            );
        }

        // Draw buildings
        for (i, building) in self.buildings.iter().enumerate() {
            let color = building.get_color();
            let radius = building.get_radius();

            // Draw building circle
            draw_circle(building.position.x, building.position.y, radius, color);

            // Draw building type indicator
            match building.building_type {
                BuildingType::Village => {
                    draw_circle(building.position.x, building.position.y, radius * 0.5, WHITE);
                }
                BuildingType::Tower => {
                    draw_rectangle(
                        building.position.x - 10.0,
                        building.position.y - 15.0,
                        20.0,
                        30.0,
                        WHITE,
                    );
                }
                BuildingType::Forge => {
                    draw_triangle(
                        vec2(building.position.x, building.position.y - 12.0),
                        vec2(building.position.x - 12.0, building.position.y + 12.0),
                        vec2(building.position.x + 12.0, building.position.y + 12.0),
                        WHITE,
                    );
                }
            }

            // Draw selection indicator
            if Some(i) == self.selected_building {
                draw_circle_lines(
                    building.position.x,
                    building.position.y,
                    radius + 5.0,
                    3.0,
                    YELLOW,
                );
            }

            // Draw unit count
            let text = format!("{}", building.unit_count);
            let text_size = measure_text(&text, None, 20, 1.0);
            draw_text(
                &text,
                building.position.x - text_size.width / 2.0,
                building.position.y + 5.0,
                20.0,
                BLACK,
            );
        }

        // Draw drag preview if dragging
        if let Some(drag_idx) = self.dragging_from {
            let mouse_pos = vec2(mouse_position().0, mouse_position().1);
            let drag_pos = self.buildings[drag_idx].position;

            // Check if hovering over a target building
            let mut hovering_target = None;
            for (i, building) in self.buildings.iter().enumerate() {
                if i != drag_idx {
                    let dist = mouse_pos.distance(building.position);
                    if dist < building.get_radius() {
                        hovering_target = Some(i);
                        break;
                    }
                }
            }

            if let Some(target_idx) = hovering_target {
                // Hovering over a building - show path
                let target_pos = self.buildings[target_idx].position;
                let waypoints = self.find_path(drag_pos, target_pos);

                if waypoints.is_empty() {
                    // No path available
                    draw_line(
                        drag_pos.x,
                        drag_pos.y,
                        target_pos.x,
                        target_pos.y,
                        4.0,
                        Color::new(1.0, 0.0, 0.0, 0.7),
                    );
                    let mid_point = (drag_pos + target_pos) / 2.0;
                    draw_text(
                        "NO PATH!",
                        mid_point.x - 30.0,
                        mid_point.y,
                        20.0,
                        RED,
                    );
                } else {
                    // Draw the actual path
                    let is_direct = waypoints.len() == 2;
                    let path_color = if is_direct {
                        Color::new(0.0, 1.0, 0.0, 0.7) // Green for direct
                    } else {
                        Color::new(1.0, 1.0, 0.0, 0.7) // Yellow for detour
                    };

                    for j in 0..waypoints.len() - 1 {
                        draw_line(
                            waypoints[j].x,
                            waypoints[j].y,
                            waypoints[j + 1].x,
                            waypoints[j + 1].y,
                            4.0,
                            path_color,
                        );
                    }

                    // Draw waypoint markers
                    for (j, waypoint) in waypoints.iter().enumerate() {
                        if j > 0 && j < waypoints.len() - 1 {
                            draw_circle(waypoint.x, waypoint.y, 5.0, path_color);
                        }
                    }

                    // Draw status text
                    let status_text = if is_direct { "Direct" } else { "Detour" };
                    let mid_point = (drag_pos + target_pos) / 2.0;
                    let text_size = measure_text(status_text, None, 22, 1.0);
                    draw_text(
                        status_text,
                        mid_point.x - text_size.width / 2.0,
                        mid_point.y,
                        22.0,
                        if is_direct { GREEN } else { YELLOW },
                    );
                }
            } else {
                // Not hovering over a building - just show simple drag line
                draw_line(
                    drag_pos.x,
                    drag_pos.y,
                    mouse_pos.x,
                    mouse_pos.y,
                    3.0,
                    Color::new(1.0, 1.0, 1.0, 0.5),
                );
            }
        }

        // Draw editor mode UI
        if self.editor.active {
            self.draw_editor_ui();
        }
    }

    fn draw_editor_ui(&self) {
        let mouse_pos = vec2(mouse_position().0, mouse_position().1);

        // Draw semi-transparent overlay at top
        draw_rectangle(0.0, 0.0, MAP_WIDTH, 150.0, Color::new(0.0, 0.0, 0.0, 0.7));

        // Editor mode title
        draw_text("=== EDITOR MODE ===", 10.0, 25.0, 30.0, YELLOW);
        draw_text("Press 'E' to exit editor", 10.0, 50.0, 18.0, WHITE);

        // Current tool display
        let tool_name = self.editor.get_tool_name();
        draw_text(&format!("Current Tool: {}", tool_name), 10.0, 75.0, 22.0, ORANGE);

        // Tool selection instructions
        draw_text("Tools: [1]Village [2]Tower [3]Forge [4]Rock [5]Tree [6]Delete", 10.0, 100.0, 16.0, LIGHTGRAY);
        draw_text("Controls: [O]Change Owner [S]Save [L]Load [C]Clear", 10.0, 120.0, 16.0, LIGHTGRAY);

        // Draw preview of what will be placed
        match self.editor.current_tool {
            EditorTool::PlaceBuilding(bt, owner) => {
                let color = match owner {
                    Player::Player1 => BLUE,
                    Player::Player2 => RED,
                    Player::Neutral => GRAY,
                };

                let radius = match bt {
                    BuildingType::Village => 30.0,
                    BuildingType::Tower => 35.0,
                    BuildingType::Forge => 25.0,
                };

                // Draw preview at mouse position with transparency
                draw_circle(mouse_pos.x, mouse_pos.y, radius, Color::new(color.r, color.g, color.b, 0.5));

                // Draw building type indicator
                match bt {
                    BuildingType::Village => {
                        draw_circle(mouse_pos.x, mouse_pos.y, radius * 0.5, Color::new(1.0, 1.0, 1.0, 0.5));
                    }
                    BuildingType::Tower => {
                        draw_rectangle(
                            mouse_pos.x - 10.0,
                            mouse_pos.y - 15.0,
                            20.0,
                            30.0,
                            Color::new(1.0, 1.0, 1.0, 0.5),
                        );
                    }
                    BuildingType::Forge => {
                        draw_triangle(
                            vec2(mouse_pos.x, mouse_pos.y - 12.0),
                            vec2(mouse_pos.x - 12.0, mouse_pos.y + 12.0),
                            vec2(mouse_pos.x + 12.0, mouse_pos.y + 12.0),
                            Color::new(1.0, 1.0, 1.0, 0.5),
                        );
                    }
                }
            }
            EditorTool::PlaceObstacle(ot) => {
                let radius = match ot {
                    ObstacleType::Rock => 20.0,
                    ObstacleType::Tree => 15.0,
                };

                // Draw preview
                match ot {
                    ObstacleType::Rock => {
                        draw_circle(mouse_pos.x, mouse_pos.y, radius, Color::new(0.3, 0.3, 0.3, 0.5));
                    }
                    ObstacleType::Tree => {
                        draw_circle(mouse_pos.x, mouse_pos.y - 5.0, radius, Color::new(0.0, 0.5, 0.0, 0.5));
                    }
                }
            }
            EditorTool::Delete => {
                // Draw X cursor for delete
                draw_line(mouse_pos.x - 10.0, mouse_pos.y - 10.0, mouse_pos.x + 10.0, mouse_pos.y + 10.0, 3.0, RED);
                draw_line(mouse_pos.x - 10.0, mouse_pos.y + 10.0, mouse_pos.x + 10.0, mouse_pos.y - 10.0, 3.0, RED);

                // Highlight hovered entity
                if let Some(hovered) = self.editor.hovered_entity {
                    match hovered {
                        HoveredEntity::Building(idx) => {
                            let building = &self.buildings[idx];
                            draw_circle_lines(
                                building.position.x,
                                building.position.y,
                                building.get_radius() + 5.0,
                                3.0,
                                RED,
                            );
                        }
                        HoveredEntity::Obstacle(idx) => {
                            let obstacle = &self.obstacles[idx];
                            draw_circle_lines(
                                obstacle.position.x,
                                obstacle.position.y,
                                obstacle.radius + 5.0,
                                3.0,
                                RED,
                            );
                        }
                    }
                }
            }
        }
    }
}

#[macroquad::main("Shrooms - RTS")]
async fn main() {
    let mut game_state = GameState::new();

    loop {
        let delta = get_frame_time();

        // Update
        game_state.update(delta);
        game_state.handle_input();

        // Draw
        clear_background(Color::from_rgba(34, 139, 34, 255)); // Forest green background

        game_state.draw();

        // Draw instructions (only in game mode, not editor mode)
        if !game_state.editor.active {
            draw_text("Click & Drag: From your building to target", 10.0, 20.0, 20.0, WHITE);
            draw_text("Units auto-navigate around obstacles!", 10.0, 45.0, 18.0, YELLOW);
            draw_text("Press 'E' for Map Editor", 10.0, 70.0, 18.0, ORANGE);

            // Draw map seed info
            let seed_text = format!("Map Seed: {} (Press 'R' to regenerate)", game_state.map_seed);
            let seed_text_size = measure_text(&seed_text, None, 18, 1.0);
            draw_text(
                &seed_text,
                MAP_WIDTH - seed_text_size.width - 10.0,
                20.0,
                18.0,
                Color::new(1.0, 1.0, 1.0, 0.9),
            );
        }

        next_frame().await
    }
}
