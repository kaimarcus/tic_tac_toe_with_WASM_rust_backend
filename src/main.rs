//! Command-line interface for 3D Tic-Tac-Toe
//! 
//! This CLI version uses the same game logic as the web version,
//! ensuring consistent behavior and win detection.

use std::io::{self, Write};
use xkaitest::{GameState, Player, CellState, Position};

// ============================================================================
// Terminal Display
// ============================================================================

/// Displays the game board in the terminal with all three layers side-by-side
fn display_board(game: &GameState) {
    println!("\n3D Tic-Tac-Toe Board (Layers displayed horizontally)");
    println!("=====================================================");
    
    print_layer_headers();
    print_column_numbers();
    println!();
    
    for row in 0..3 {
        print_row(game, row);
        if row < 2 {
            print_row_separator();
        }
    }
    
    println!("\n* = Invalid position (center of middle board)");
    println!();
}

/// Prints the layer headers (X, Y, Z)
fn print_layer_headers() {
    print!("     ");
    for (i, name) in ["X", "Y", "Z"].iter().enumerate() {
        print!("Layer {} ({})        ", i + 1, name);
    }
    println!();
}

/// Prints column numbers for all layers
fn print_column_numbers() {
    print!("     ");
    for _ in 0..3 {
        print!("  1 | 2 | 3       ");
    }
    println!();
}

/// Prints a single row across all three layers
fn print_row(game: &GameState, row: usize) {
    print!("{}      ", (b'A' + row as u8) as char);
    for layer in 0..3 {
        for col in 0..3 {
            let symbol = cell_symbol(game, layer, row, col);
            print!("{}", symbol);
            if col < 2 {
                print!(" | ");
            }
        }
        if layer < 2 {
            print!("         ");
        }
    }
    println!();
}

/// Returns the display symbol for a cell
fn cell_symbol(game: &GameState, layer: usize, row: usize, col: usize) -> char {
    match game.board[layer][row][col] {
        CellState::Empty => ' ',
        CellState::Occupied(Player::X) => 'X',
        CellState::Occupied(Player::O) => 'O',
        CellState::Invalid => '*',
    }
}

/// Prints separator lines between rows
fn print_row_separator() {
    print!("     ");
    for _ in 0..3 {
        print!(" ---+---+---      ");
    }
    println!();
}

// ============================================================================
// Input Handling
// ============================================================================

/// Gets and parses player input from the command line
/// 
/// Expected format: LayerRowCol (e.g., XA1, YB2, ZC3)
/// - Layer: X (0), Y (1), or Z (2)
/// - Row: A (0), B (1), or C (2)
/// - Col: 1 (0), 2 (1), or 3 (2)
/// 
/// Returns None if the player wants to quit or if the input is invalid
fn get_player_input(player: Player) -> Option<Position> {
    print!(
        "Player {}'s turn. Enter move (e.g., XA1, YB2, ZC3) or 'quit' to exit: ",
        player.symbol()
    );
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim().to_uppercase();
    
    if input == "QUIT" || input == "Q" {
        return None;
    }
    
    parse_coordinates(&input)
}

/// Parses a 3-character coordinate string into a Position
fn parse_coordinates(input: &str) -> Option<Position> {
    if input.len() != 3 {
        return None;
    }
    
    let mut chars = input.chars();
    let layer_char = chars.next()?;
    let row_char = chars.next()?;
    let col_char = chars.next()?;
    
    let layer = match layer_char {
        'X' => 0,
        'Y' => 1,
        'Z' => 2,
        _ => return None,
    };
    
    let row = match row_char {
        'A' => 0,
        'B' => 1,
        'C' => 2,
        _ => return None,
    };
    
    let col = match col_char {
        '1' => 0,
        '2' => 1,
        '3' => 2,
        _ => return None,
    };
    
    Some(Position { layer, row, col })
}

// ============================================================================
// Game Status Display
// ============================================================================

/// Displays the current game status (move count, turn)
fn display_status(game: &GameState, move_count: usize) {
    println!("Move #{}", move_count + 1);
    
    if game.game_over {
        if let Some(winner) = game.winner {
            println!("\n🎉 Player {} WINS! 🎉", winner.symbol());
            if !game.winning_cells.is_empty() {
                print!("Winning line: ");
                for pos in &game.winning_cells {
                    print!("{}{}{}  ", 
                        ['X', 'Y', 'Z'][pos.layer],
                        (b'A' + pos.row as u8) as char,
                        pos.col + 1
                    );
                }
                println!();
            }
        } else {
            println!("\n🤝 It's a DRAW! 🤝");
        }
    }
}

// ============================================================================
// Main Game Loop
// ============================================================================

/// Main entry point for the CLI version of 3D Tic-Tac-Toe
fn main() {
    print_welcome_message();
    
    let mut game = GameState::new();
    let mut move_count = 0;
    
    loop {
        display_board(&game);
        display_status(&game, move_count);
        
        if game.game_over {
            break;
        }
        
        let position = match get_player_input(game.current_player) {
            Some(pos) => pos,
            None => {
                println!("Game ended. Thanks for playing!");
                return;
            }
        };
        
        match game.make_move(position) {
            Ok(()) => {
                move_count += 1;
            }
            Err(e) => {
                println!("❌ Invalid move: {}", e);
                continue;
            }
        }
    }
    
    display_board(&game);
    display_status(&game, move_count);
    println!("\nThanks for playing 3D Tic-Tac-Toe!");
}

/// Prints the welcome message and instructions
fn print_welcome_message() {
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║           Welcome to 3D Tic-Tac-Toe!                      ║");
    println!("╚════════════════════════════════════════════════════════════╝");
    println!();
    println!("Two players: X and O");
    println!();
    println!("COORDINATE SYSTEM:");
    println!("  Layers: X (top), Y (middle), Z (bottom)");
    println!("  Rows:   A (top), B (middle), C (bottom)");
    println!("  Cols:   1 (left), 2 (center), 3 (right)");
    println!();
    println!("HOW TO PLAY:");
    println!("  • Enter moves using format: LayerRowCol");
    println!("  • Examples: XA1, YB2, ZC3");
    println!("  • The center position (YB2) is invalid");
    println!("  • Type 'quit' or 'q' to exit anytime");
    println!();
    println!("FEATURES:");
    println!("  ✓ Win detection (49 possible winning lines)");
    println!("  ✓ Move validation");
    println!("  ✓ Draw detection");
    println!();
}
