use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Player {
    X,
    O,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum CellState {
    Empty,
    Occupied(Player),
    Invalid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub layer: usize,
    pub row: usize,
    pub col: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Move {
    pub position: Position,
    pub player: Player,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub board: [[[CellState; 3]; 3]; 3],
    pub current_player: Player,
    pub game_over: bool,
    pub winner: Option<Player>,
    pub winning_cells: Vec<Position>,
    pub player_count: usize,
    // Maps potential winning positions to the two positions that would complete the line, organized by player
    pub potential_wins: HashMap<Player, HashMap<Position, Vec<(Position, Position)>>>,
}

impl GameState {
    pub fn new() -> Self {
        let mut board = [[[CellState::Empty; 3]; 3]; 3];
        
        // Set center position as invalid
        board[1][1][1] = CellState::Invalid;
        
        Self {
            board,
            current_player: Player::X,
            game_over: false,
            winner: None,
            winning_cells: Vec::new(),
            player_count: 2, // Always 2 players
            potential_wins: HashMap::new(),
        }
    }
    
    pub fn is_valid_move(&self, position: Position) -> bool {
        if position.layer >= 3 || position.row >= 3 || position.col >= 3 {
            return false;
        }
        
        // Center position is always invalid
        if position.layer == 1 && position.row == 1 && position.col == 1 {
            return false;
        }
        
        self.board[position.layer][position.row][position.col] == CellState::Empty
    }
    
    pub fn make_move(&mut self, position: Position) -> Result<(), String> {
        if !self.is_valid_move(position) {
            return Err("Invalid move".to_string());
        }
        
        if self.game_over {
            return Err("Game is over".to_string());
        }
        
        self.board[position.layer][position.row][position.col] = CellState::Occupied(self.current_player);

        // Check for immediate win
        if let Some(winning_cells) = self.check_winning_move(position) {
            println!("IMMEDIATE WIN DETECTED! Winning cells: {:?}", winning_cells);
            self.game_over = true;
            self.winner = Some(self.current_player);
            self.winning_cells = winning_cells;
            return Ok(());
        } else if self.is_board_full() {
            println!("Board is full - game over");
            self.game_over = true;
            return Ok(());
        } else {
            // Switch players
            self.current_player = self.get_next_player();
            println!("Switched to player {:?}, updating potential wins...", self.current_player);
            self.update_potential_wins(position, self.current_player);
        }
        
        Ok(())
    }
    
    pub fn get_next_player(&self) -> Player {
        match self.current_player {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }
    
    pub fn is_board_full(&self) -> bool {
        for layer in 0..3 {
            for row in 0..3 {
                for col in 0..3 {
                    if layer == 1 && row == 1 && col == 1 {
                        continue; // Skip invalid center
                    }
                    if self.board[layer][row][col] == CellState::Empty {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn check_winning_move(&mut self, position: Position) -> Option<Vec<Position>> {
        if let Some(player_wins) = self.potential_wins.get(&self.current_player) {
            if let Some(completions) = player_wins.get(&position) {
                // Return the winning line (position + the two positions that complete it)
                if !completions.is_empty() {
                    return Some(vec![completions[0].0, completions[0].1, position]);
                }
            }
        }
        None
    }
   
    
    fn update_potential_wins(&mut self, position: Position, player: Player) {
        println!("Updating potential wins for player {:?} at position {:?}", player, position);
        
        // Get all adjacent positions (excluding center)
        let adjacent_positions = self.get_adjacent_positions(position);
        println!("Found {} adjacent positions: {:?}", adjacent_positions.len(), adjacent_positions);
        
        // Check each adjacent position for the same player
        for adj_pos in adjacent_positions {
            if self.board[adj_pos.layer][adj_pos.row][adj_pos.col] == CellState::Occupied(player) {
                println!("Found adjacent position {:?} occupied by same player", adj_pos);
                // We have two positions of the same player, find the third position that completes the line
                if let Some(third_pos) = self.find_completing_position(position, adj_pos) {
                    println!("Found completing position {:?} for line {:?} -> {:?}", third_pos, position, adj_pos);
                                    // Add this potential win to the map for this player
                self.potential_wins.entry(player).or_insert_with(HashMap::new)
                    .entry(third_pos).or_insert_with(Vec::new).push((position, adj_pos));
                }
            }
        }
        
        println!("Current potential wins map: {:?}", self.potential_wins);
        
        // Print detailed breakdown of potential wins for each player
        for (player, player_wins) in &self.potential_wins {
            println!("Player {:?} potential wins:", player);
            for (potential_pos, completions) in player_wins {
                println!("  Potential win at {:?} can be completed by:", potential_pos);
                for (pos1, pos2) in completions {
                    println!("    {:?} + {:?} -> {:?}", pos1, pos2, potential_pos);
                }
            }
        }
    }
    
    fn get_adjacent_positions(&self, position: Position) -> Vec<Position> {
        let mut adjacent = Vec::new();
        
        // Check all 26 directions (3x3x3 - 1 for the position itself)
        for layer_offset in -1..=1 {
            for row_offset in -1..=1 {
                for col_offset in -1..=1 {
                    if layer_offset == 0 && row_offset == 0 && col_offset == 0 {
                        continue; // Skip the position itself
                    }
                    
                    let new_layer = position.layer as i32 + layer_offset;
                    let new_row = position.row as i32 + row_offset;
                    let new_col = position.col as i32 + col_offset;
                    
                    // Check bounds
                    if new_layer >= 0 && new_layer < 3 && 
                       new_row >= 0 && new_row < 3 && 
                       new_col >= 0 && new_col < 3 {
                        
                        let adj_pos = Position {
                            layer: new_layer as usize,
                            row: new_row as usize,
                            col: new_col as usize,
                        };
                        
                        // Skip center position
                        if !(adj_pos.layer == 1 && adj_pos.row == 1 && adj_pos.col == 1) {
                            adjacent.push(adj_pos);
                        }
                    }
                }
            }
        }
        
        adjacent
    }
    
    fn find_completing_position(&self, pos1: Position, pos2: Position) -> Option<Position> {
        // Calculate the direction vector from pos1 to pos2
        let dl = pos2.layer as i32 - pos1.layer as i32;
        let dr = pos2.row as i32 - pos1.row as i32;
        let dc = pos2.col as i32 - pos1.col as i32;
        
        // The third position should be in the same direction
        let third_layer = pos2.layer as i32 + dl;
        let third_row = pos2.row as i32 + dr;
        let third_col = pos2.col as i32 + dc;
        
        // Check bounds
        if third_layer >= 0 && third_layer < 3 && 
           third_row >= 0 && third_row < 3 && 
           third_col >= 0 && third_col < 3 {
            
            let third_pos = Position {
                layer: third_layer as usize,
                row: third_row as usize,
                col: third_col as usize,
            };
            
            // Skip center position
            if !(third_pos.layer == 1 && third_pos.row == 1 && third_pos.col == 1) {
                return Some(third_pos);
            }
        }
        
        // Also check the opposite direction
        let third_layer = pos1.layer as i32 - dl;
        let third_row = pos1.row as i32 - dr;
        let third_col = pos1.col as i32 - dc;
        
        if third_layer >= 0 && third_layer < 3 && 
           third_row >= 0 && third_row < 3 && 
           third_col >= 0 && third_col < 3 {
            
            let third_pos = Position {
                layer: third_layer as usize,
                row: third_row as usize,
                col: third_col as usize,
            };
            
            // Skip center position
            if !(third_pos.layer == 1 && third_pos.row == 1 && third_pos.col == 1) {
                return Some(third_pos);
            }
        }
        
        None
    }
    
    pub fn find_forced_move(&self) -> Option<Position> {
        // Check if current player can win on their next move
        // Look for positions that complete a potential win
        if let Some(opponent_wins) = self.potential_wins.get(&self.get_next_player()) {
            if opponent_wins.len() == 1 {
                if let Some(blocking_pos) = opponent_wins.keys().next() {
                    return Some(*blocking_pos);
                }
            }
        }
        
        None
    }
    
    pub fn get_available_moves(&self) -> Vec<Position> {
        let mut moves = Vec::new();
        for layer in 0..3 {
            for row in 0..3 {
                for col in 0..3 {
                    // Skip invalid center position
                    if layer == 1 && row == 1 && col == 1 {
                        continue;
                    }
                    if self.board[layer][row][col] == CellState::Empty {
                        moves.push(Position { layer, row, col });
                    }
                }
            }
        }
        moves
    }
    

    
    pub fn reset(&mut self) {
        self.board = [[[CellState::Empty; 3]; 3]; 3];
        self.board[1][1][1] = CellState::Invalid; // Set center as invalid
        self.current_player = Player::X;
        self.game_over = false;
        self.winner = None;
        self.winning_cells.clear();
        self.potential_wins.clear();
    }
}

// WASM bindings for JavaScript
#[wasm_bindgen]
pub struct Game {
    state: GameState,
}

#[wasm_bindgen]
impl Game {
    pub fn new() -> Self {
        Self {
            state: GameState::new(),
        }
    }
    
    pub fn make_move(&mut self, layer: usize, row: usize, col: usize) -> Result<(), JsValue> {
        let position = Position { layer, row, col };
        self.state.make_move(position).map_err(|e| JsValue::from_str(&e))
    }
    
    pub fn is_valid_move(&self, layer: usize, row: usize, col: usize) -> bool {
        let position = Position { layer, row, col };
        self.state.is_valid_move(position)
    }
    
    pub fn get_current_player(&self) -> String {
        match self.state.current_player {
            Player::X => "X".to_string(),
            Player::O => "O".to_string(),
        }
    }
    
    pub fn is_game_over(&self) -> bool {
        self.state.game_over
    }
    
    pub fn get_winner(&self) -> Option<String> {
        self.state.winner.map(|p| match p {
            Player::X => "X".to_string(),
            Player::O => "O".to_string(),
        })
    }
    
    pub fn get_winning_cells(&self) -> Vec<js_sys::Object> {
        self.state.winning_cells.iter().map(|pos| {
            let obj = js_sys::Object::new();
            js_sys::Reflect::set(&obj, &"layer".into(), &pos.layer.into()).unwrap();
            js_sys::Reflect::set(&obj, &"row".into(), &pos.row.into()).unwrap();
            js_sys::Reflect::set(&obj, &"col".into(), &pos.col.into()).unwrap();
            obj
        }).collect()
    }
    
    pub fn find_forced_move(&self) -> Option<js_sys::Object> {
        self.state.find_forced_move().map(|pos| {
            let obj = js_sys::Object::new();
            js_sys::Reflect::set(&obj, &"layer".into(), &pos.layer.into()).unwrap();
            js_sys::Reflect::set(&obj, &"row".into(), &pos.row.into()).unwrap();
            js_sys::Reflect::set(&obj, &"col".into(), &pos.col.into()).unwrap();
            obj
        })
    }
    
    pub fn get_available_moves(&self) -> Vec<js_sys::Object> {
        self.state.get_available_moves().iter().map(|pos| {
            let obj = js_sys::Object::new();
            js_sys::Reflect::set(&obj, &"layer".into(), &pos.layer.into()).unwrap();
            js_sys::Reflect::set(&obj, &"row".into(), &pos.row.into()).unwrap();
            js_sys::Reflect::set(&obj, &"col".into(), &pos.col.into()).unwrap();
            obj
        }).collect()
    }
    
    pub fn reset(&mut self) {
        self.state.reset();
    }
    
    pub fn set_player_count(&mut self, count: usize) {
        self.state.player_count = count;
    }
    
    pub fn get_board_state(&self) -> js_sys::Array {
        let result = js_sys::Array::new();
        for layer in 0..3 {
            let layer_array = js_sys::Array::new();
            for row in 0..3 {
                let row_array = js_sys::Array::new();
                for col in 0..3 {
                    let cell_value = match self.state.board[layer][row][col] {
                        CellState::Empty => "empty",
                        CellState::Occupied(Player::X) => "X",
                        CellState::Occupied(Player::O) => "O",
                        CellState::Invalid => "invalid",
                    };
                    row_array.push(&cell_value.into());
                }
                layer_array.push(&row_array);
            }
            result.push(&layer_array);
        }
        result
    }
}
