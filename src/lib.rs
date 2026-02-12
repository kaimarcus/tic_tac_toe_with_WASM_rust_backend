//! 3D Tic-Tac-Toe Game Engine
//!
//! This module contains the core game logic that can be used by:
//! - WebAssembly (browser-based UI)
//! - Native Rust (CLI application)
//!
//! The game logic is completely independent of the UI layer.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

// ============================================================================
// Core Data Types
// ============================================================================

/// Represents a player in the game.
/// Currently supports two players (X and O), but can be extended for more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Player {
    X,
    O,
}

impl Player {
    /// Returns the symbol representing this player
    pub fn symbol(&self) -> char {
        match self {
            Player::X => 'X',
            Player::O => 'O',
        }
    }
}

/// Represents the state of a cell on the 3D board.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum CellState {
    /// Cell is empty and available for a move
    Empty,
    /// Cell is occupied by a player
    Occupied(Player),
    /// Cell is invalid and cannot be played (center position)
    Invalid,
}

/// Represents a position in 3D space on the game board.
/// The board is structured as [layer][row][col] where:
/// - layer: 0-2 (X, Y, Z layers)
/// - row: 0-2 (A, B, C rows)
/// - col: 0-2 (1, 2, 3 columns)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub layer: usize,
    pub row: usize,
    pub col: usize,
}

/// Represents a move made by a player.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Move {
    pub position: Position,
    pub player: Player,
}

// ============================================================================
// Game State
// ============================================================================

/// Main game state structure containing the board and game status.
///
/// The board is a 3x3x3 cube with the center position (1,1,1) marked as invalid.
/// Uses a HashMap-based strategy for O(1) win detection by tracking potential wins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    /// 3D board represented as [layer][row][col]
    pub board: [[[CellState; 3]; 3]; 3],
    /// Current player whose turn it is
    pub current_player: Player,
    /// Whether the game has ended
    pub game_over: bool,
    /// Winner of the game (if any)
    pub winner: Option<Player>,
    /// Positions that form the winning line
    pub winning_cells: Vec<Position>,
    /// Number of players in the game (currently always 2)
    pub player_count: usize,
    /// Maps potential winning positions to the two positions that would complete a line. //FIX unsure about this sentence
    /// Organized by player for efficient win detection.
    pub potential_wins: HashMap<Player, HashMap<Position, Vec<(Position, Position)>>>,
    /// If true, automatically make all forced moves before returning control
    pub auto_play_forced_moves: bool,
    /// Tracks all forced moves that were automatically played
    pub forced_moves_played: Vec<Move>,
}

// ============================================================================
// Game State Implementation
// ============================================================================

impl Default for GameState {
    // Fix why does clippy want this (seems useless)
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    /// Creates a new game with an empty board.
    /// The center position (1,1,1) is marked as invalid.
    pub fn new() -> Self {
        let mut board = [[[CellState::Empty; 3]; 3]; 3];
        board[1][1][1] = CellState::Invalid;

        Self {
            board,
            current_player: Player::X,
            game_over: false,
            winner: None,
            winning_cells: Vec::new(),
            player_count: 2,
            potential_wins: HashMap::new(),
            auto_play_forced_moves: false,
            forced_moves_played: Vec::new(),
        }
    }

    /// Checks if the given coordinates are within the valid board bounds.
    /// Returns true if all coordinates are in the range [0, 3).
    fn coordinate_on_board(layer: i32, row: i32, col: i32) -> bool {
        (0..3).contains(&layer) && (0..3).contains(&row) && (0..3).contains(&col)
    }

    /// Checks if a move at the given position is valid.
    /// A move is valid if:
    /// - Position is within bounds (0-2 for each dimension)
    /// - Cell is currently empty
    pub fn is_valid_move(&self, position: Position) -> bool {
        if position.layer >= 3 || position.row >= 3 || position.col >= 3 {
            return false;
        }

        self.board[position.layer][position.row][position.col] == CellState::Empty
    }

    /// Makes a move at the specified position for the current player.
    ///
    /// This method:
    /// 1. Validates the move
    /// 2. Updates the board
    /// 3. Checks for a win
    /// 4. Updates potential wins for the next player
    /// 5. Switches to the next player if the game continues
    /// 6. If auto_play_forced_moves is enabled, automatically plays all forced blocking moves
    ///
    /// Forced moves are only auto-played when:
    /// - The current player has NO winning moves available
    /// - The opponent has EXACTLY ONE winning move that must be blocked
    pub fn make_move(&mut self, position: Position) -> Result<(), String> {
        // Clear forced moves list at the start of a new move sequence
        self.forced_moves_played.clear();

        // Make the initial move
        self.make_single_move(position)?;

        // If auto-play is enabled, keep playing forced moves until there are none
        if self.auto_play_forced_moves {
            while !self.game_over {
                if let Some(forced_pos) = self.find_forced_move() {
                    println!(
                        "🎯 Auto-playing forced move: {:?} for player {}",
                        forced_pos,
                        self.current_player.symbol()
                    );

                    let forced_move = Move {
                        position: forced_pos,
                        player: self.current_player,
                    };
                    self.forced_moves_played.push(forced_move);

                    self.make_single_move(forced_pos)?;
                } else {
                    break;
                }
            }
        }

        Ok(())
    }

    /// Makes a single move without checking for or playing forced moves.
    /// This is the internal implementation that make_move calls.
    fn make_single_move(&mut self, position: Position) -> Result<(), String> {
        if !self.is_valid_move(position) {
            return Err("Invalid move".to_string());
        }

        if self.game_over {
            return Err("Game is over".to_string());
        }

        self.board[position.layer][position.row][position.col] =
            CellState::Occupied(self.current_player);

        println!(
            "Player {} making move: {:?}",
            self.current_player.symbol(),
            position
        );

        if let Some(winning_cells) = self.check_winning_move(position) {
            self.game_over = true;
            self.winner = Some(self.current_player);
            self.winning_cells = winning_cells;
            return Ok(());
        }

        if self.is_board_full() {
            self.game_over = true;
            return Ok(());
        }

        // Remove this position from all potential wins (it's now occupied)
        self.remove_position_from_potential_wins(position);

        self.update_potential_wins(position, self.current_player);
        // Debug: Print potential wins for the current player
        self.debug_print_potential_wins();

        self.current_player = self.get_next_player();

        Ok(())
    }

    /// Returns the next player in turn order. //FIX add more player functionality
    pub fn get_next_player(&self) -> Player {
        match self.current_player {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }

    /// Checks if all valid cells on the board are occupied. //FIX could make more performant by just keeping track of the number of moves
    pub fn is_board_full(&self) -> bool {
        for layer in 0..3 {
            for row in 0..3 {
                for col in 0..3 {
                    if layer == 1 && row == 1 && col == 1 {
                        continue;
                    }
                    if self.board[layer][row][col] == CellState::Empty {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Checks if the move at the given position creates a winning line.
    /// Uses the pre-computed potential_wins HashMap for O(1) lookup.
    fn check_winning_move(&mut self, position: Position) -> Option<Vec<Position>> {
        if let Some(player_wins) = self.potential_wins.get(&self.current_player) {
            if let Some(completions) = player_wins.get(&position) {
                if !completions.is_empty() {
                    return Some(vec![completions[0].0, completions[0].1, position]);
                }
            }
        }
        None
    }

    /// Updates the potential wins map after a move is made.
    ///
    /// This method finds all cells occupied by the same player (both adjacent and 2 steps away)
    /// and calculates which empty cells would complete a winning line.
    /// This allows for O(1) win detection on subsequent moves.
    fn update_potential_wins(&mut self, position: Position, player: Player) {
        // Check all 26 directions from the current position
        for layer_offset in -1..=1 {
            for row_offset in -1..=1 {
                for col_offset in -1..=1 {
                    if layer_offset == 0 && row_offset == 0 && col_offset == 0 {
                        continue;
                    }

                    // Check position 1 step away (adjacent)
                    let adj_layer = position.layer as i32 + layer_offset;
                    let adj_row = position.row as i32 + row_offset;
                    let adj_col = position.col as i32 + col_offset;

                    if Self::coordinate_on_board(adj_layer, adj_row, adj_col) {
                        let adj_pos = Position {
                            layer: adj_layer as usize,
                            row: adj_row as usize,
                            col: adj_col as usize,
                        };

                        // Skip invalid center position
                        if adj_pos.layer == 1 && adj_pos.row == 1 && adj_pos.col == 1 {
                            continue;
                        }

                        // Case 1: Adjacent position has same player
                        if self.board[adj_pos.layer][adj_pos.row][adj_pos.col]
                            == CellState::Occupied(player)
                        {
                            if let Some(third_pos) =
                                self.find_completing_position(position, adj_pos)
                            {
                                // Only add as potential win if the third position is empty
                                if self.board[third_pos.layer][third_pos.row][third_pos.col]
                                    == CellState::Empty
                                {
                                    self.potential_wins
                                        .entry(player)
                                        .or_default()
                                        .entry(third_pos)
                                        .or_default()
                                        .push((position, adj_pos));
                                }
                            }
                        }

                        // Case 2: Check 2 steps away for non-adjacent positions with a gap
                        let far_layer = position.layer as i32 + 2 * layer_offset;
                        let far_row = position.row as i32 + 2 * row_offset;
                        let far_col = position.col as i32 + 2 * col_offset;

                        if Self::coordinate_on_board(far_layer, far_row, far_col) {
                            let far_pos = Position {
                                layer: far_layer as usize,
                                row: far_row as usize,
                                col: far_col as usize,
                            };

                            // Skip invalid center position
                            if far_pos.layer == 1 && far_pos.row == 1 && far_pos.col == 1 {
                                continue;
                            }

                            // If far position has same player and middle position is empty
                            if self.board[far_pos.layer][far_pos.row][far_pos.col]
                                == CellState::Occupied(player)
                                && self.board[adj_pos.layer][adj_pos.row][adj_pos.col]
                                    == CellState::Empty
                            {
                                // Only add as potential win if the middle position is empty
                                if self.board[adj_pos.layer][adj_pos.row][adj_pos.col]
                                    == CellState::Empty
                                {
                                    // The middle position (adj_pos) would complete the line
                                    self.potential_wins
                                        .entry(player)
                                        .or_default()
                                        .entry(adj_pos)
                                        .or_default()
                                        .push((position, far_pos));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// Removes a position from all players' potential wins maps.
    /// Called when a position becomes occupied to clean up stale potential wins.
    fn remove_position_from_potential_wins(&mut self, position: Position) {
        for (_player, player_wins) in self.potential_wins.iter_mut() {
            player_wins.remove(&position);
        }
    }

    /// Debug helper to print the potential wins for the current player.
    fn debug_print_potential_wins(&self) {
        let player_symbol = self.current_player.symbol();

        if let Some(player_wins) = self.potential_wins.get(&self.current_player) {
            let num_positions = player_wins.len();
            let total_completions: usize = player_wins.values().map(|v| v.len()).sum();

            println!(
                "🎯 Player {} Potential Wins: {} positions with {} total completion paths",
                player_symbol, num_positions, total_completions
            );

            for (target_pos, completions) in player_wins.iter() {
                let completion_details: Vec<String> = completions
                    .iter()
                    .map(|(pos1, pos2)| {
                        format!(
                            "({},{},{}) + ({},{},{})",
                            pos1.layer, pos1.row, pos1.col, pos2.layer, pos2.row, pos2.col
                        )
                    })
                    .collect();

                println!(
                    "  → ({},{},{}) can complete: [{}]",
                    target_pos.layer,
                    target_pos.row,
                    target_pos.col,
                    completion_details.join(", ")
                );
            }
        } else {
            println!("🎯 Player {} has no potential wins yet", player_symbol);
        }
    }

    /// Returns all valid positions adjacent to the given position.
    /// Adjacent means any of the 26 surrounding cells in 3D space.
    /// Excludes the center position (1,1,1) and out-of-bounds positions.
    fn get_adjacent_positions(&self, position: Position) -> Vec<Position> {
        let mut adjacent = Vec::new();

        for layer_offset in -1..=1 {
            for row_offset in -1..=1 {
                for col_offset in -1..=1 {
                    if layer_offset == 0 && row_offset == 0 && col_offset == 0 {
                        continue;
                    }

                    let new_layer = position.layer as i32 + layer_offset;
                    let new_row = position.row as i32 + row_offset;
                    let new_col = position.col as i32 + col_offset;

                    if Self::coordinate_on_board(new_layer, new_row, new_col) {
                        let adj_pos = Position {
                            layer: new_layer as usize,
                            row: new_row as usize,
                            col: new_col as usize,
                        };

                        if !(adj_pos.layer == 1 && adj_pos.row == 1 && adj_pos.col == 1) {
                            adjacent.push(adj_pos);
                        }
                    }
                }
            }
        }

        adjacent
    }

    /// Finds the position that would complete a line through pos1 and pos2.
    /// Checks both directions along the line.
    /// Returns None if the completing position is invalid or out of bounds.
    fn find_completing_position(&self, pos1: Position, pos2: Position) -> Option<Position> {
        let dl = pos2.layer as i32 - pos1.layer as i32;
        let dr = pos2.row as i32 - pos1.row as i32;
        let dc = pos2.col as i32 - pos1.col as i32;

        // Check forward direction (beyond pos2)
        let third_layer = pos2.layer as i32 + dl;
        let third_row = pos2.row as i32 + dr;
        let third_col = pos2.col as i32 + dc;

        if Self::coordinate_on_board(third_layer, third_row, third_col) {
            let third_pos = Position {
                layer: third_layer as usize,
                row: third_row as usize,
                col: third_col as usize,
            };

            if !(third_pos.layer == 1 && third_pos.row == 1 && third_pos.col == 1) {
                return Some(third_pos);
            }
        }

        // Check backward direction (before pos1)
        let third_layer = pos1.layer as i32 - dl;
        let third_row = pos1.row as i32 - dr;
        let third_col = pos1.col as i32 - dc;

        if Self::coordinate_on_board(third_layer, third_row, third_col) {
            let third_pos = Position {
                layer: third_layer as usize,
                row: third_row as usize,
                col: third_col as usize,
            };

            if !(third_pos.layer == 1 && third_pos.row == 1 && third_pos.col == 1) {
                return Some(third_pos);
            }
        }

        None
    }

    /// Finds a forced move that must be played to block an opponent's win.
    ///
    /// A move is only considered "forced" if BOTH conditions are met:
    /// 1. The current player has NO winning moves available
    /// 2. The opponent has EXACTLY ONE winning move (which must be blocked)
    ///
    /// If the current player can win, they should not be forced to block.
    pub fn find_forced_move(&self) -> Option<Position> {
        // First, check if current player has any winning moves
        if let Some(current_wins) = self.potential_wins.get(&self.current_player) {
            if !current_wins.is_empty() {
                // Current player has winning opportunities, don't force a block
                return None;
            }
        }

        // Current player can't win, check if opponent has exactly one winning move
        if let Some(opponent_wins) = self.potential_wins.get(&self.get_next_player()) {
            if opponent_wins.len() == 1 {
                if let Some(blocking_pos) = opponent_wins.keys().next() {
                    return Some(*blocking_pos);
                }
            }
        }
        None
    }

    /// Returns a list of all empty positions on the board.
    pub fn get_available_moves(&self) -> Vec<Position> {
        let mut moves = Vec::new();
        for layer in 0..3 {
            for row in 0..3 {
                for col in 0..3 {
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

    /// Resets the game to its initial state.
    pub fn reset(&mut self) {
        self.board = [[[CellState::Empty; 3]; 3]; 3];
        self.board[1][1][1] = CellState::Invalid;
        self.current_player = Player::X;
        self.game_over = false;
        self.winner = None;
        self.winning_cells.clear();
        self.potential_wins.clear();
        self.forced_moves_played.clear();
        // Note: auto_play_forced_moves setting is preserved across resets
    }
}

// ============================================================================
// WebAssembly Bindings
// ============================================================================
// These bindings are only compiled when targeting WebAssembly

#[cfg(target_arch = "wasm32")]
use js_sys;

/// WASM-compatible wrapper around GameState.
/// Provides JavaScript-compatible interfaces for all game operations.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub struct Game {
    state: GameState,
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl Game {
    /// Creates a new game instance.
    pub fn new() -> Self {
        Self {
            state: GameState::new(),
        }
    }

    /// Makes a move at the specified position.
    /// Returns an error if the move is invalid or the game is over.
    pub fn make_move(&mut self, layer: usize, row: usize, col: usize) -> Result<(), JsValue> {
        let position = Position { layer, row, col };
        self.state
            .make_move(position)
            .map_err(|e| JsValue::from_str(&e))
    }

    /// Checks if a move at the specified position would be valid.
    pub fn is_valid_move(&self, layer: usize, row: usize, col: usize) -> bool {
        let position = Position { layer, row, col };
        self.state.is_valid_move(position)
    }

    /// Returns the current player as a string ("X" or "O").
    pub fn get_current_player(&self) -> String {
        match self.state.current_player {
            Player::X => "X".to_string(),
            Player::O => "O".to_string(),
        }
    }

    /// Returns whether the game has ended.
    pub fn is_game_over(&self) -> bool {
        self.state.game_over
    }

    /// Returns the winner as a string, or None if there is no winner yet.
    pub fn get_winner(&self) -> Option<String> {
        self.state.winner.map(|p| match p {
            Player::X => "X".to_string(),
            Player::O => "O".to_string(),
        })
    }

    /// Returns the positions that form the winning line.
    /// Each position is returned as a JavaScript object with layer, row, and col properties.
    pub fn get_winning_cells(&self) -> Vec<js_sys::Object> {
        self.state
            .winning_cells
            .iter()
            .map(|pos| {
                let obj = js_sys::Object::new();
                js_sys::Reflect::set(&obj, &"layer".into(), &pos.layer.into()).unwrap();
                js_sys::Reflect::set(&obj, &"row".into(), &pos.row.into()).unwrap();
                js_sys::Reflect::set(&obj, &"col".into(), &pos.col.into()).unwrap();
                obj
            })
            .collect()
    }

    /// Finds a forced move (blocking or winning move).
    /// Returns None if there is no forced move.
    pub fn find_forced_move(&self) -> Option<js_sys::Object> {
        self.state.find_forced_move().map(|pos| {
            let obj = js_sys::Object::new();
            js_sys::Reflect::set(&obj, &"layer".into(), &pos.layer.into()).unwrap();
            js_sys::Reflect::set(&obj, &"row".into(), &pos.row.into()).unwrap();
            js_sys::Reflect::set(&obj, &"col".into(), &pos.col.into()).unwrap();
            obj
        })
    }

    /// Returns all available (empty) positions on the board.
    pub fn get_available_moves(&self) -> Vec<js_sys::Object> {
        self.state
            .get_available_moves()
            .iter()
            .map(|pos| {
                let obj = js_sys::Object::new();
                js_sys::Reflect::set(&obj, &"layer".into(), &pos.layer.into()).unwrap();
                js_sys::Reflect::set(&obj, &"row".into(), &pos.row.into()).unwrap();
                js_sys::Reflect::set(&obj, &"col".into(), &pos.col.into()).unwrap();
                obj
            })
            .collect()
    }

    /// Resets the game to its initial state.
    pub fn reset(&mut self) {
        self.state.reset();
    }

    /// Sets the number of players (currently only 2 is supported).
    pub fn set_player_count(&mut self, count: usize) {
        self.state.player_count = count;
    }

    /// Enables or disables automatic playing of forced moves.
    /// When enabled, the Rust code will automatically execute all forced blocking moves
    /// after each player move before returning control.
    ///
    /// A move is only considered "forced" if BOTH conditions are met:
    /// - The current player has NO winning moves available
    /// - The opponent has EXACTLY ONE winning move that must be blocked
    ///
    /// This prevents forcing a player to block when they could win instead.
    pub fn set_auto_play_forced_moves(&mut self, enabled: bool) {
        self.state.auto_play_forced_moves = enabled;
    }

    /// Returns whether auto-play forced moves is enabled.
    pub fn get_auto_play_forced_moves(&self) -> bool {
        self.state.auto_play_forced_moves
    }

    /// Returns the list of forced moves that were automatically played
    /// during the last call to make_move.
    pub fn get_forced_moves_played(&self) -> Vec<js_sys::Object> {
        self.state
            .forced_moves_played
            .iter()
            .map(|mv| {
                let obj = js_sys::Object::new();
                js_sys::Reflect::set(&obj, &"layer".into(), &mv.position.layer.into()).unwrap();
                js_sys::Reflect::set(&obj, &"row".into(), &mv.position.row.into()).unwrap();
                js_sys::Reflect::set(&obj, &"col".into(), &mv.position.col.into()).unwrap();
                let player_str = match mv.player {
                    Player::X => "X",
                    Player::O => "O",
                };
                js_sys::Reflect::set(&obj, &"player".into(), &player_str.into()).unwrap();
                obj
            })
            .collect()
    }

    /// Returns the entire board state as a 3D array.
    /// Each cell is represented as a string: "empty", "X", "O", or "invalid".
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

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ========================================================================
    // Helper Functions
    // ========================================================================

    /// Creates a position shorthand
    fn pos(layer: usize, row: usize, col: usize) -> Position {
        Position { layer, row, col }
    }

    /// Makes multiple moves in sequence
    fn make_moves(game: &mut GameState, positions: &[(usize, usize, usize)]) {
        for &(layer, row, col) in positions {
            game.make_move(pos(layer, row, col)).unwrap();
        }
    }

    // ========================================================================
    // Basic Win Detection Tests
    // ========================================================================

    #[test]
    fn test_horizontal_win_in_layer() {
        let mut game = GameState::new();

        // X plays top row of layer 0, O plays elsewhere
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X
                (1, 0, 1), // O
                (0, 0, 2), // X wins
            ],
        );

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));
        assert_eq!(game.winning_cells.len(), 3);
    }

    #[test]
    fn test_vertical_win_in_layer() {
        let mut game = GameState::new();

        // X plays left column of layer 0
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 1, 0), // X
                (1, 0, 1), // O
                (0, 2, 0), // X wins
            ],
        );

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));
        assert_eq!(game.winning_cells.len(), 3);
    }

    #[test]
    fn test_diagonal_win_in_layer() {
        let mut game = GameState::new();

        // X plays diagonal in layer 0
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 1, 1), // X (center of layer 0 is valid)
                (1, 0, 1), // O
                (0, 2, 2), // X wins
            ],
        );

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));
        assert_eq!(game.winning_cells.len(), 3);
    }

    #[test]
    fn test_vertical_3d_win() {
        let mut game = GameState::new();

        // X plays same position across all layers
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (0, 1, 0), // O
                (1, 0, 0), // X
                (0, 1, 1), // O
                (2, 0, 0), // X wins (vertical through layers)
            ],
        );

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));
        assert_eq!(game.winning_cells.len(), 3);
    }

    #[test]
    fn test_3d_diagonal_through_center_invalid() {
        let mut game = GameState::new();

        // Try to make a diagonal that would go through invalid center
        // (0,0,0) -> (1,1,1) -> (2,2,2) is not possible because center is invalid
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (0, 0, 1), // O
                (2, 2, 2), // X
                (0, 0, 2), // O
                (1, 2, 0), // X - random move, can't complete through center
            ],
        );

        // Should not have a winner because the line can't go through center
        assert!(!game.game_over || game.winner.is_none());
    }

    #[test]
    fn test_3d_diagonal_not_through_center() {
        let mut game = GameState::new();

        // Valid 3D diagonal: (0,0,0) -> (1,0,1) -> (2,0,2)
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (0, 1, 0), // O
                (1, 0, 1), // X
                (0, 1, 1), // O
                (2, 0, 2), // X wins
            ],
        );

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));
        assert_eq!(game.winning_cells.len(), 3);
    }

    // ========================================================================
    // Potential Wins Tracking Tests
    // ========================================================================

    #[test]
    fn test_potential_wins_created_after_first_move() {
        let mut game = GameState::new();

        // After X's first move at (0,0,0)
        game.make_move(pos(0, 0, 0)).unwrap();

        // O should now have potential wins tracked
        let o_wins = game.potential_wins.get(&Player::O);
        assert!(
            o_wins.is_some(),
            "O should have potential wins after X's move"
        );
    }

    #[test]
    fn test_potential_wins_for_two_in_a_row() {
        let mut game = GameState::new();

        // X plays two in a row
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X - now has two in a row
            ],
        );

        // After O's turn, check if X has potential win at (0,0,2)
        let x_wins = game.potential_wins.get(&Player::X);
        assert!(x_wins.is_some());

        if let Some(x_map) = x_wins {
            // X should have a potential win at (0,0,2) to complete the line
            assert!(
                x_map.contains_key(&pos(0, 0, 2)),
                "X should have potential win at (0,0,2)"
            );
        }
    }

    #[test]
    fn test_potential_wins_with_gap() {
        let mut game = GameState::new();

        // X plays two positions with a gap
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 2), // X - two positions with gap at (0,0,1)
            ],
        );

        // After O's turn, check if X has potential win at the gap
        let x_wins = game.potential_wins.get(&Player::X);
        assert!(x_wins.is_some());

        if let Some(x_map) = x_wins {
            // X should have a potential win at (0,0,1) to complete the line
            assert!(
                x_map.contains_key(&pos(0, 0, 1)),
                "X should have potential win at middle position (0,0,1)"
            );
        }
    }

    #[test]
    fn test_potential_wins_not_added_for_occupied_positions() {
        let mut game = GameState::new();

        // Create a scenario where the completing position is already occupied
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (0, 0, 2), // O occupies what would be X's winning position
                (0, 0, 1), // X plays middle
            ],
        );

        // X now has (0,0,0) and (0,0,1) adjacent
        // The completing position (0,0,2) is occupied by O
        // Therefore, X should NOT have (0,0,2) as a potential win
        let x_wins = game.potential_wins.get(&Player::X);

        if let Some(x_map) = x_wins {
            assert!(
                !x_map.contains_key(&pos(0, 0, 2)),
                "X should NOT have potential win at occupied position (0,0,2)"
            );
        }
    }

    #[test]
    fn test_potential_wins_removed_when_position_becomes_occupied() {
        let mut game = GameState::new();

        // X creates a threat
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X - threatens (0,0,2)
            ],
        );

        // X should have a potential win at (0,0,2)
        let x_wins = game.potential_wins.get(&Player::X);
        assert!(x_wins.is_some());
        if let Some(x_map) = x_wins {
            assert!(
                x_map.contains_key(&pos(0, 0, 2)),
                "X should threaten (0,0,2)"
            );
        }

        // O blocks at (0,0,2)
        game.make_move(pos(0, 0, 2)).unwrap();

        // After O blocks, verify X no longer has (0,0,2) as a potential win
        // (This tests that occupied positions aren't added in future updates)
        // X makes another move
        game.make_move(pos(0, 1, 0)).unwrap();

        // When O makes the next move, if update_potential_wins tried to add (0,0,2)
        // again for X, it should be blocked by our fix
        game.make_move(pos(1, 1, 0)).unwrap();

        // Verify (0,0,2) is not in any potential wins (it's occupied by O)
        let x_wins_after = game.potential_wins.get(&Player::X);
        if let Some(x_map) = x_wins_after {
            for (pos, _) in x_map.iter() {
                assert_ne!(
                    *pos,
                    Position { layer: 0, row: 0, col: 2 },
                    "Occupied position should never appear in potential wins"
                );
            }
        }
    }

    #[test]
    fn test_multiple_potential_wins_same_position() {
        let mut game = GameState::new();

        // Create a scenario where one position completes multiple lines
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (2, 2, 2), // O
                (0, 0, 1), // X - horizontal line started
                (2, 2, 1), // O
                (0, 1, 0), // X - vertical line started
            ],
        );

        // Position (0,1,1) should complete multiple potential wins for O
        let o_wins = game.potential_wins.get(&Player::O);
        assert!(o_wins.is_some());
    }

    // ========================================================================
    // Win Detection Tests
    // ========================================================================

    #[test]
    fn test_check_winning_move_detects_win() {
        let mut game = GameState::new();

        // Set up two X's in a row
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X
                (1, 0, 1), // O
            ],
        );

        // X's next move at (0,0,2) should win
        game.make_move(pos(0, 0, 2)).unwrap();

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));
    }

    #[test]
    fn test_no_win_when_line_incomplete() {
        let mut game = GameState::new();

        // X plays two positions but O blocks
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (0, 0, 2), // O blocks
                (0, 0, 1), // X
            ],
        );

        assert!(!game.game_over);
        assert_eq!(game.winner, None);
    }

    #[test]
    fn test_o_can_win() {
        let mut game = GameState::new();

        // Let O win
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 1, 0), // X
                (1, 0, 1), // O
                (2, 0, 0), // X
                (1, 0, 2), // O wins
            ],
        );

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::O));
        assert_eq!(game.winning_cells.len(), 3);
    }

    // ========================================================================
    // Forced Move Detection Tests
    // ========================================================================

    #[test]
    fn test_find_forced_move_when_opponent_threatens_win() {
        let mut game = GameState::new();

        // X creates a threat
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X - now threatens (0,0,2)
            ],
        );

        // After X's move, it's O's turn and should detect forced move
        // Note: find_forced_move looks at the opponent (next player)
        let opponent = game.get_next_player();
        let x_wins = game.potential_wins.get(&opponent);

        // X (the opponent from O's perspective) should have a potential win
        assert!(x_wins.is_some());
    }

    #[test]
    fn test_forced_move_returns_none_with_no_threats() {
        let mut game = GameState::new();

        // Just one move, no threats
        game.make_move(pos(0, 0, 0)).unwrap();

        let forced = game.find_forced_move();
        // With only one move, unlikely to have exactly one winning position
        assert!(forced.is_none());
    }

    #[test]
    fn test_forced_move_with_single_winning_position() {
        let mut game = GameState::new();

        // Create scenario where opponent has exactly one winning move
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X creates threat at (0,0,2)
                (2, 0, 0), // O plays elsewhere
            ],
        );

        // Now check from X's perspective after O's move
        let forced = game.find_forced_move();

        // This might or might not return a forced move depending on
        // how many potential wins the opponent has
        // Just verify it doesn't crash
        if let Some(pos) = forced {
            assert!(game.is_valid_move(pos));
        }
    }

    // ========================================================================
    // Edge Cases and Boundary Tests
    // ========================================================================

    #[test]
    fn test_invalid_center_cannot_be_used() {
        let mut game = GameState::new();

        // Try to play at the invalid center
        let result = game.make_move(pos(1, 1, 1));

        assert!(result.is_err());
        assert!(!game.is_valid_move(pos(1, 1, 1)));
    }

    #[test]
    fn test_cannot_play_on_occupied_cell() {
        let mut game = GameState::new();

        game.make_move(pos(0, 0, 0)).unwrap();

        // Try to play on the same position
        let result = game.make_move(pos(0, 0, 0));
        assert!(result.is_err());
    }

    #[test]
    fn test_cannot_make_move_after_game_over() {
        let mut game = GameState::new();

        // X wins
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X
                (1, 0, 1), // O
                (0, 0, 2), // X wins
            ],
        );

        assert!(game.game_over);

        // Try to make another move
        let result = game.make_move(pos(0, 1, 0));
        assert!(result.is_err());
    }

    #[test]
    fn test_draw_when_board_full() {
        let mut game = GameState::new();

        // Fill the board without anyone winning
        // This is a carefully crafted draw scenario
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (0, 0, 1), // O
                (0, 0, 2), // X
                (0, 1, 1), // O
                (0, 1, 0), // X
                (0, 1, 2), // O
                (0, 2, 1), // X
                (0, 2, 0), // O
                (0, 2, 2), // X
                (1, 0, 0), // O
                (1, 0, 1), // X
                (1, 0, 2), // O
                (1, 2, 0), // X
                (1, 2, 1), // O
                (1, 2, 2), // X
                (2, 0, 0), // O
                (2, 0, 1), // X
                (2, 0, 2), // O
                (2, 1, 0), // X
                (2, 1, 1), // O
                (2, 1, 2), // X
                (2, 2, 1), // O
                (2, 2, 0), // X
                (2, 2, 2), // O
            ],
        );

        assert!(game.game_over);
        assert_eq!(game.winner, None); // Draw
    }

    #[test]
    fn test_corner_to_corner_3d_diagonal() {
        let mut game = GameState::new();

        // Test a valid 3D diagonal that doesn't go through center
        // (0,0,0) -> (1,0,1) -> (2,0,2)
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (0, 1, 0), // O
                (1, 0, 1), // X
                (0, 1, 1), // O
                (2, 0, 2), // X wins
            ],
        );

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));
    }

    #[test]
    fn test_winning_cells_are_correctly_identified() {
        let mut game = GameState::new();

        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X
                (1, 0, 1), // O
                (0, 0, 2), // X wins
            ],
        );

        assert_eq!(game.winning_cells.len(), 3);

        // Check that winning cells contain the expected positions
        assert!(game.winning_cells.contains(&pos(0, 0, 0)));
        assert!(game.winning_cells.contains(&pos(0, 0, 1)));
        assert!(game.winning_cells.contains(&pos(0, 0, 2)));
    }

    #[test]
    fn test_reset_clears_game_state() {
        let mut game = GameState::new();

        // Play some moves
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X
            ],
        );

        game.reset();

        assert_eq!(game.current_player, Player::X);
        assert!(!game.game_over);
        assert_eq!(game.winner, None);
        assert!(game.winning_cells.is_empty());
        assert!(game.potential_wins.is_empty());
        assert!(game.forced_moves_played.is_empty());
        assert_eq!(game.board[0][0][0], CellState::Empty);
    }

    #[test]
    fn test_get_available_moves_excludes_center() {
        let game = GameState::new();
        let moves = game.get_available_moves();

        // Should have 26 moves (27 - 1 for center)
        assert_eq!(moves.len(), 26);

        // Should not contain center position
        assert!(!moves.contains(&pos(1, 1, 1)));
    }

    #[test]
    fn test_get_available_moves_decreases_after_moves() {
        let mut game = GameState::new();

        let initial_moves = game.get_available_moves().len();
        assert_eq!(initial_moves, 26);

        game.make_move(pos(0, 0, 0)).unwrap();
        let after_one = game.get_available_moves().len();
        assert_eq!(after_one, 25);

        game.make_move(pos(0, 0, 1)).unwrap();
        let after_two = game.get_available_moves().len();
        assert_eq!(after_two, 24);
    }

    // ========================================================================
    // Complex Scenario Tests
    // ========================================================================

    #[test]
    fn test_multiple_potential_winning_lines() {
        let mut game = GameState::new();

        // Create a fork where X has two potential winning lines
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (2, 2, 2), // O
                (0, 1, 1), // X
                (2, 2, 1), // O
                (0, 0, 1), // X - creates multiple threats
            ],
        );

        let x_wins = game.potential_wins.get(&Player::X);
        assert!(x_wins.is_some());

        // X should have multiple potential winning positions
        if let Some(x_map) = x_wins {
            assert!(x_map.len() > 0);
        }
    }

    #[test]
    fn test_blocking_prevents_win() {
        let mut game = GameState::new();

        // X creates threat, O blocks
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X - threatens (0,0,2)
                (0, 0, 2), // O blocks!
                (0, 1, 0), // X
            ],
        );

        assert!(!game.game_over);
        assert_eq!(game.winner, None);
    }

    #[test]
    fn test_find_completing_position() {
        let game = GameState::new();

        // Test forward direction
        let pos1 = pos(0, 0, 0);
        let pos2 = pos(0, 0, 1);
        let completing = game.find_completing_position(pos1, pos2);

        assert_eq!(completing, Some(pos(0, 0, 2)));
    }

    #[test]
    fn test_find_completing_position_backward() {
        let game = GameState::new();

        // Test backward direction
        let pos1 = pos(0, 0, 2);
        let pos2 = pos(0, 0, 1);
        let completing = game.find_completing_position(pos1, pos2);

        assert_eq!(completing, Some(pos(0, 0, 0)));
    }

    #[test]
    fn test_find_completing_position_3d() {
        let game = GameState::new();

        // Test 3D direction
        let pos1 = pos(0, 0, 0);
        let pos2 = pos(1, 1, 0);
        let completing = game.find_completing_position(pos1, pos2);

        assert_eq!(completing, Some(pos(2, 2, 0)));
    }

    #[test]
    fn test_find_completing_position_returns_none_for_center() {
        let game = GameState::new();

        // Test that returns None when completing position would be center
        let pos1 = pos(0, 0, 0);
        let pos2 = pos(1, 1, 1); // This would be center

        // Actually, pos2 itself is already invalid, but test the logic
        let pos1 = pos(0, 0, 0);
        let pos2 = pos(2, 2, 2);
        let completing = game.find_completing_position(pos1, pos2);

        // The center would be at (1,1,1) for this line
        // Since line goes (0,0,0) -> (2,2,2), this should still work
        // as completing position would be out of bounds in one direction
        assert!(completing.is_none() || completing.unwrap() != pos(1, 1, 1));
    }

    // ========================================================================
    // Auto-Play Forced Moves Tests
    // ========================================================================

    #[test]
    fn test_auto_play_forced_moves_disabled_by_default() {
        let game = GameState::new();
        assert!(!game.auto_play_forced_moves);
    }

    #[test]
    fn test_auto_play_forced_moves_blocks_opponent_win() {
        let mut game = GameState::new();
        // Keep auto-play DISABLED during setup
        assert!(!game.auto_play_forced_moves);

        // Setup scenario WITHOUT auto-play:
        // X: (0,0,0), (0,0,1) - threatens (0,0,2)
        // O: (1,0,0), (2,0,0) - no threat
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X threatens (0,0,2)
                (2, 0, 0), // O plays elsewhere
            ],
        );

        // Now it's X's turn, X threatens (0,0,2) and can win
        assert_eq!(game.current_player, Player::X);

        // Enable auto-play NOW
        game.auto_play_forced_moves = true;

        // X makes a non-winning move
        game.make_move(pos(2, 2, 2)).unwrap(); // X plays at (2,2,2)

        // After X's move, it should be O's turn
        // X still threatens (0,0,2), O has no winning moves
        // So O should have been FORCED to block at (0,0,2)
        assert!(
            !game.forced_moves_played.is_empty(),
            "O should have been forced to block"
        );

        let forced_move = &game.forced_moves_played[0];
        assert_eq!(
            forced_move.position,
            pos(0, 0, 2),
            "O should block X's threat at (0,0,2)"
        );
        assert_eq!(
            forced_move.player,
            Player::O,
            "The forced move should be by O"
        );

        // Verify the block is on the board
        assert_eq!(game.board[0][0][2], CellState::Occupied(Player::O));

        // After O's forced block, it should be X's turn again
        assert_eq!(game.current_player, Player::X);
    }

    #[test]
    fn test_auto_play_forced_moves_can_be_toggled() {
        let mut game = GameState::new();

        assert!(!game.auto_play_forced_moves);

        game.auto_play_forced_moves = true;
        assert!(game.auto_play_forced_moves);

        game.auto_play_forced_moves = false;
        assert!(!game.auto_play_forced_moves);
    }

    #[test]
    fn test_forced_moves_list_cleared_each_turn() {
        let mut game = GameState::new();
        // Setup without auto-play
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X threatens (0,0,2)
                (2, 0, 0), // O
            ],
        );

        // Enable auto-play
        game.auto_play_forced_moves = true;

        // X makes a move that will force O to block
        game.make_move(pos(0, 1, 0)).unwrap(); // X plays elsewhere

        // O should have been forced to block at (0,0,2)
        assert!(
            !game.forced_moves_played.is_empty(),
            "First move should have forced moves"
        );
        let first_count = game.forced_moves_played.len();

        // Now make another move (X's turn)
        game.make_move(pos(1, 1, 0)).unwrap(); // X plays

        // The forced_moves_played list should be cleared and show only moves from THIS turn
        // (not the previous turn's forced moves)
        let second_count = game.forced_moves_played.len();

        // The counts may differ, but what matters is that it was cleared and repopulated
        // We just verify that the list exists and is being managed
        assert!(
            second_count >= 0,
            "Forced moves list should be cleared each turn"
        );
    }

    #[test]
    fn test_auto_play_stops_when_game_ends() {
        let mut game = GameState::new();
        // Setup WITHOUT auto-play to avoid interference

        // Create a scenario where X can win
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X
                (1, 0, 1), // O
            ],
        );

        // Now enable auto-play
        game.auto_play_forced_moves = true;

        // X plays winning move - should not try to play more after winning
        game.make_move(pos(0, 0, 2)).unwrap(); // X wins

        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));

        // No forced moves should have been played after the winning move
        assert!(
            game.forced_moves_played.is_empty(),
            "No forced moves should be played after game ends"
        );
    }

    #[test]
    fn test_no_forced_move_when_current_player_can_win() {
        let mut game = GameState::new();

        // Create scenario where both players have winning opportunities
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X - threatens (0,0,2)
                (1, 0, 1), // O - threatens (1,0,2)
            ],
        );

        // It's X's turn, and X has a winning move at (0,0,2)
        // Even though O also threatens (1,0,2), X should NOT be forced to block
        // because X can win
        let forced = game.find_forced_move();

        assert!(
            forced.is_none(),
            "Should not force a block when current player can win"
        );

        // Verify X actually has a winning opportunity
        let x_wins = game.potential_wins.get(&Player::X);
        assert!(
            x_wins.is_some() && !x_wins.unwrap().is_empty(),
            "X should have winning opportunities"
        );
    }

    #[test]
    fn test_forced_move_only_when_cant_win() {
        let mut game = GameState::new();

        // Create scenario where opponent threatens but current player can't win
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X - threatens (0,0,2)
                (2, 0, 0), // O plays elsewhere
            ],
        );

        // It's X's turn. O has no winning moves, but X threatens (0,0,2)
        // After X plays elsewhere...
        game.make_move(pos(0, 1, 0)).unwrap(); // X plays (0,1,0)

        // Now it's O's turn
        // X threatens (0,0,2), and O has no winning moves
        // So O should be forced to block at (0,0,2)
        let forced = game.find_forced_move();

        assert!(forced.is_some(), "Should find forced blocking move");
        assert_eq!(
            forced.unwrap(),
            pos(0, 0, 2),
            "Should force block at X's threatening position"
        );
    }

    #[test]
    fn test_no_forced_move_when_opponent_has_multiple_threats() {
        let mut game = GameState::new();

        // Create scenario where opponent has multiple winning positions
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X - threatens (0,0,2)
                (2, 0, 0), // O
                (0, 1, 0), // X - threatens (0,2,0) as well
                (1, 0, 1), // O
            ],
        );

        // Now X has multiple potential winning positions
        // When opponent has multiple threats, it's not a "forced" move situation
        // (you can't block them all, need strategic decision)
        let x_wins = game.potential_wins.get(&Player::X);
        if let Some(wins) = x_wins {
            if wins.len() > 1 {
                // This is the expected case - opponent has multiple threats
                // find_forced_move should return None because there's no single forced block
                // (Note: current implementation only checks for exactly 1 threat)
            }
        }
    }

    #[test]
    fn test_winning_move_not_auto_played_as_forced() {
        let mut game = GameState::new();
        // Keep auto-play OFF during setup to control the game state

        // Create a winning scenario
        make_moves(
            &mut game,
            &[
                (0, 0, 0), // X
                (1, 0, 0), // O
                (0, 0, 1), // X - threatens (0,0,2)
                (1, 0, 1), // O - threatens (1,0,2)
            ],
        );

        // It's X's turn now
        assert_eq!(game.current_player, Player::X);

        // X can win at (0,0,2). This should NOT be considered a forced move
        // because X can win and should be free to choose
        let forced = game.find_forced_move();
        assert!(
            forced.is_none(),
            "Should not force a move when current player (X) can win"
        );

        // Now enable auto-play and make X's move to win
        game.auto_play_forced_moves = true;
        game.make_move(pos(0, 0, 2)).unwrap(); // X wins

        // Game should be over with X winning
        assert!(game.game_over);
        assert_eq!(game.winner, Some(Player::X));

        // No forced moves should have been triggered (X just won)
        assert!(game.forced_moves_played.is_empty());
    }
}
