use std::io::{self, Write};

#[derive(Clone, Copy, PartialEq)]
enum Player {
    X,
    O,
}

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Occupied(Player),
    Invalid, // For the center position
}

#[derive(Clone)]
struct Board3D {
    boards: [[[Cell; 3]; 3]; 3], // [layer][row][col]
}

impl Board3D {
    fn new() -> Self {
        let mut boards = [[[Cell::Empty; 3]; 3]; 3];
        // Make the center position (B2 on middle board) invalid
        boards[1][1][1] = Cell::Invalid;
        Board3D { boards }
    }

    fn display(&self) {
        println!("\n3D Tic-Tac-Toe Board (Layers displayed horizontally)");
        println!("=====================================================");
        
        // Print column headers for all layers
        print!("     ");
        for layer in 0..3 {
            let layer_name = match layer {
                0 => "X",
                1 => "Y", 
                2 => "Z",
                _ => unreachable!(),
            };
            print!("Layer {} ({})        ", layer + 1, layer_name);
        }
        println!();
        
        // Print column numbers for all layers
        print!("     ");
        for _ in 0..3 {
            print!("  1 | 2 | 3       ");
        }
        println!();
        
        // Print separator lines
        print!("     ");

        println!();
        
        // Print each row across all layers
        for row in 0..3 {
            print!("{}      ", (b'A' + row as u8) as char);
            for layer in 0..3 {
                for col in 0..3 {
                    match self.boards[layer][row][col] {
                        Cell::Empty => print!(" "),
                        Cell::Occupied(Player::X) => print!("X"),
                        Cell::Occupied(Player::O) => print!("O"),
                        Cell::Invalid => print!("*"),
                    }
                    if col < 2 {
                        print!(" | ");
                    }
                }
                if layer < 2 {
                    print!("         ");
                }
            }
            println!();
            
            // Print separator lines between rows (but not after the last row)
            if row < 2 {
                print!("     ");
                for _ in 0..3 {
                    print!(" ---+---+---      ");
                }
                println!();
            }
        }
        
        println!("\n* = Invalid position (center of middle board)");
        println!();
    }

    fn make_move(&mut self, layer: usize, row: usize, col: usize, player: Player) -> bool {
        if layer >= 3 || row >= 3 || col >= 3 {
            return false;
        }
        
        match self.boards[layer][row][col] {
            Cell::Empty => {
                self.boards[layer][row][col] = Cell::Occupied(player);
                true
            }
            Cell::Occupied(_) | Cell::Invalid => false,
        }
    }

    fn is_full(&self) -> bool {
        for layer in 0..3 {
            for row in 0..3 {
                for col in 0..3 {
                    if matches!(self.boards[layer][row][col], Cell::Empty) {
                        return false;
                    }
                }
            }
        }
        true
    }
}

fn get_player_input(player: Player) -> Option<(usize, usize, usize)> {
    let player_symbol = match player {
        Player::X => "X",
        Player::O => "O",
    };
    
    print!("Player {}'s turn. Enter move (e.g., XA1, YB2, ZC3) or 'quit' to exit: ", player_symbol);
    io::stdout().flush().unwrap();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let input = input.trim().to_uppercase();
    
    // Check for quit command
    if input == "QUIT" || input == "Q" {
        return None;
    }
    
    if input.len() != 3 {
        return None;
    }
    
    let layer_char = input.chars().nth(0)?;
    let row_char = input.chars().nth(1)?;
    let col_char = input.chars().nth(2)?;
    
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
    
    Some((layer, row, col))
}

fn main() {
    println!("Welcome to 3D Tic-Tac-Toe!");
    println!("Two players: X and O");
    println!("Enter moves using coordinates like XA1, YB2, ZC3");
    println!("Format: LayerRowCol (e.g., XA1 = Layer X, Row A, Col 1)");
    println!("The center position (YB2) is invalid and marked with *");
    println!("Game continues until board is full or you quit");
    
    let mut board = Board3D::new();
    let mut current_player = Player::X;
    let mut move_count = 0;
    
    loop {
        board.display();
        println!("Move #{}", move_count + 1);
        
        // Current player's turn
        let move_coords = if let Some(coords) = get_player_input(current_player) {
            coords
        } else {
            println!("Game ended. Thanks for playing!");
            return;
        };
        
        // Make the move
        if !board.make_move(move_coords.0, move_coords.1, move_coords.2, current_player) {
            println!("Invalid move! That position is already occupied or invalid.");
            continue;
        }
        
        move_count += 1;
        
        // Check if board is full
        if board.is_full() {
            board.display();
            println!("Board is full! Game over.");
            break;
        }
        
        // Switch players
        current_player = match current_player {
            Player::X => Player::O,
            Player::O => Player::X,
        };
    }
    
    println!("\nThanks for playing 3D Tic-Tac-Toe!");
}


