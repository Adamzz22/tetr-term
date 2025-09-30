use crossterm::{
    event::{poll, read, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
    cursor::MoveTo,
    style::{Print,Stylize,PrintStyledContent, Color},
    ExecutableCommand,
};
use std::io::stdout;
use std::time::{Duration, Instant};

use rand::prelude::*;

mod piece;
use piece::Piece;


const WIDTH: usize = 10;
const HEIGHT: usize = 20;
const rotate_interval: Duration = Duration::from_millis(100);
const gravity_interval: Duration = Duration::from_millis(400);
const move_interval: Duration = Duration::from_millis(2);




fn main() {

    let mut stdout = stdout();

    let mut bag: Vec<char> = Vec::new();

    let mut current_piece = Piece::new(&choose_random_piece(&mut bag)); // Create a new piece

    let mut board = [[0; WIDTH]; HEIGHT];


    let mut last_grav_update = Instant::now();
    let mut last_rotation_time = Instant::now();
    let mut last_move_time = Instant::now();
    let mut last_move_made = String::new();
    

    let mut saved_piece: Option<Piece> = None;

    enable_raw_mode().expect("Failed to enable raw mode for keyboard input");

    render_piece(&current_piece, &mut board);
    draw_board(&board, &mut stdout);

    loop{

        if Instant::now().duration_since(last_grav_update) >= gravity_interval{

            if check_fail(&board){
                println!("Game Over!");
                disable_raw_mode().expect("Failed to disable raw mode");
                break;
            }
            for i in 0..HEIGHT {
                for j in 0..WIDTH {
                    if board[i][j] == 57 {
                        _log_to_file(&format!("Hint at ({}, {})", j, i));
                    }
                }
            }

            if move_piece(&current_piece, 0, 1, &mut board){
                current_piece.y += 1; // Move piece down
                add_hint(&current_piece, &mut board);
                render_piece(&current_piece, &mut board);
                draw_board(&mut board, &mut stdout);

                } else {
                    convert_piece_to_static(&mut board); // Convert piece to static
                    current_piece = Piece::new(&choose_random_piece(&mut bag)); // Create a new piece
                }
                    check_for_line_clears(&mut board,&mut stdout);
                    last_grav_update = Instant::now();
        }



        // keyboard input handling
        if poll(Duration::from_millis(1)).expect("Failed to poll for keyboard input") {
            if let Event::Key(event) = read().expect("Failed to read keyboard input") {
                match event.code {
                    KeyCode::Char('A') | KeyCode::Char('a') => {
                        if Instant::now().duration_since(last_move_time) >= move_interval || last_move_made != "left" {
                            // Move left
                        if move_piece(&current_piece, -1, 0, &mut board) {
                            current_piece.x -= 1; // Move piece left
                            add_hint(&current_piece, &mut board);
                            render_piece(&current_piece, &mut board);
                            draw_board(&mut board, &mut stdout);
                        }
                        last_move_time = Instant::now();
                        last_move_made = "left".to_string();
                        } 
                    }
                    KeyCode::Char('D') | KeyCode::Char('d') => {
                        if Instant::now().duration_since(last_move_time) >= move_interval || last_move_made != "right" {
                         if move_piece(&current_piece, 1, 0, &mut board) {
                            current_piece.x += 1; // Move piece left
                            add_hint(&current_piece, &mut board);
                            render_piece(&current_piece, &mut board);
                            draw_board(&mut board, &mut stdout);
                        }
                        last_move_made = "right".to_string();
                        last_move_time = Instant::now();
                    }
                    }
                    KeyCode::Char('S') | KeyCode::Char('s') => {
                        if move_piece(&current_piece, 0, 1, &mut board){
                            current_piece.y += 1; // Move piece down
                            add_hint(&current_piece, &mut board);
                            render_piece(&current_piece, &mut board);
                            draw_board(&mut board, &mut stdout);
                        }
                    }
                    KeyCode::Char('E') | KeyCode::Char('e') => {
                        if Instant::now().duration_since(last_rotation_time) >= Duration::from_millis(200){
                            rotate_piece_clockwise(&mut current_piece, &mut board); 
                            add_hint(&current_piece, &mut board);
                            render_piece(&current_piece, &mut board);
                            draw_board(&mut board, &mut stdout);
                            last_rotation_time = Instant::now();
                    }
                }
                    KeyCode::Char('Q') | KeyCode::Char('q') => {
                        if Instant::now().duration_since(last_rotation_time) >= Duration::from_millis(200) {
                            rotate_piece_counter_clockwise(&mut current_piece, &mut board);
                            add_hint(&current_piece, &mut board);
                            render_piece(&current_piece, &mut board);
                            draw_board(&mut board, &mut stdout);
                            last_rotation_time = Instant::now();
                    }
                    }
                    KeyCode::Char(' ') => {
                        current_piece.y += hard_drop(&current_piece, &mut board); // Hard drop
                        render_piece(&current_piece, &mut board);
                        draw_board(&mut board, &mut stdout);
                    }
                    KeyCode::Esc => break, // Quit game
                    _ => {}
                }
            }
        }
       

    }



}

fn print_border_row(left: char, fill: char, right: char, width: usize) {
    print!("{}", left);
    for _ in 0..(width * 2) {
        print!("{}", fill);
    }
    print!("{}", right);
}







fn draw_board(board: &[[i32; WIDTH]; HEIGHT],stdout: &mut std::io::Stdout) {
    // Clear terminal
    let _ = stdout.execute(Clear(ClearType::All));

    // Draw top border
    stdout.execute(MoveTo(0, 0)).unwrap();
    print_border_row('+', '-', '+', WIDTH * 3);

    // Draw grid with left/right borders
    for y in 0..HEIGHT {
        // Move to next row
        stdout.execute(MoveTo(30, (y + 1) as u16)).unwrap();
        print!("|"); // Left border

        for x in 0..WIDTH {
            let cell = if board[y][x] == 0 {
                "░░".with(Color::DarkGrey) // Visible empty cell
            } else if board[y][x] == 1 || board[y][x] == 8 {
                "██".with(Color::Magenta)
            } else if board[y][x] == 2 || board[y][x] == 16 { 
                "██".with(Color::Cyan)
            } else if board[y][x] == 3 || board[y][x] == 24 {
                "██".with(Color::Blue)
            } else if board[y][x] == 4 || board[y][x] == 32 {
                "██".with(Color::Green)
            } else if board[y][x] == 5 || board[y][x] == 40 {
                "██".with(Color::Red)
            } else if board[y][x] == 6 || board[y][x] == 48 {
                "██".with(Color::Yellow)
            } else if board[y][x] == 7 || board[y][x] == 56 {
                "██".with(Color::DarkYellow)
            } else if board[y][x] == 57{
                "░░".with(Color::Magenta)
            } else if board[y][x] == 114{
                "░░".with(Color::Cyan)
            } else if board[y][x] == 171{
                "░░".with(Color::Blue)
            } else if board[y][x] == 228{
                "░░".with(Color::Green)
            } else if board[y][x] == 285{
                "░░".with(Color::Red)
            } else if board[y][x] == 342{
                "░░".with(Color::Yellow)
            } else if board[y][x] == 399{
                "░░".with(Color::DarkYellow)
            }else {

                panic!("Unexpected value in board at ({}, {}) item {}", x, y,board[y][x]);
            };
            stdout.execute(PrintStyledContent(cell)).unwrap();
        }

        print!("|"); // Right border
    }

    // Draw bottom border
    stdout.execute(MoveTo(0, (HEIGHT + 1) as u16)).unwrap();
    print_border_row('+', '-', '+', WIDTH * 3);
}


fn render_piece(piece: &Piece, board: &mut [[i32; WIDTH]; HEIGHT]) {

    // clear old piece from the board 
    for i in 0..HEIGHT {
        for j in 0..WIDTH {
            if board[i][j] >= 8 && board[i][j] <= 56 { // Check if the cell is part of the falling piece
                board[i][j] = 0;
            }
        }
    }

    for i in 0..4 {
        for j in 0..4 {
            if piece.shape[piece.orientation - 1 ][i][j] != 0 {
                let board_x = piece.x + j;
                let board_y = piece.y + i;
                if board_y <= HEIGHT && board_x <= WIDTH {
                    board[board_y][board_x] = piece.color_num * 8; // I multiply it by 8 so when checking for collisions , I know if this is the falling piece or a static block
                }
            }
        }
    }
}
fn move_piece(piece: &Piece,x_movement: isize,y_movement: isize,board: &[[i32; WIDTH]; HEIGHT]) -> bool{ 

    let temp_new_x = ((piece.x) as isize + x_movement); 
    let temp_new_y = ((piece.y) as isize + y_movement);

    if temp_new_x < 0 || temp_new_y < 0 {
        return false;
    }

    let new_x = temp_new_x as usize;
    let new_y = temp_new_y as usize;


    for i in 0..4 {
        for j in 0..4 {
            if piece.shape[piece.orientation - 1 ][i][j] == 1 {
                let board_x = new_x + j;
                let board_y = new_y + i;
                if board_y >= HEIGHT || board_x >= WIDTH || (board[board_y][board_x] != 0 && board[board_y][board_x] < 8) {
                    return false;
                }
            }
        }
    }   

    return true;
}
fn convert_piece_to_static(board: &mut [[i32; WIDTH]; HEIGHT]){
    for i in 0..HEIGHT {
        for j in 0..WIDTH {
            if board[i][j] >= 8 {
                board[i][j] = board[i][j] / 8; // Convert to static piece by adding 8
            }
        }
    }
}
fn check_for_line_clears(board: &mut [[i32; WIDTH]; HEIGHT], stdout : &mut std::io::Stdout) {
    for i in (0..HEIGHT){
        if board[i].iter().all(|&x| x != 0 && x < 8) { // Check if the row is full of static pieces
            for j in 0..WIDTH {
                board[i][j] = 0; // Clear the row
            }
            // Shift all rows above down
            for k in (1..=i).rev() {
                board[k] = board[k - 1];
            }
            // Clear the top row
            board[0] = [0; WIDTH];
        }
    }
}
// to prevent long streaks of no specific piece from popping up , I'll implement a bag system which
// ensures that at least every piece shows up within 7 rounds
fn choose_random_piece(bag: &mut Vec<char> ) -> String{
   if bag.is_empty(){
       *bag = ['I','O','T','L','J','S','Z'].to_vec();
   }


   let choice = rand::rng().gen_range(0..(bag.len()));

   let piece = (bag.remove(choice)).to_string();

   return piece 
}

fn rotate_piece_clockwise(piece: &mut Piece, &mut board: &mut [[i32; WIDTH]; HEIGHT]) {
    piece.orientation = piece.orientation % 4 + 1;
    if move_piece(&piece, 0 , 0 , &board){
        //
    } else {
        piece.orientation = (piece.orientation + 2) % 4 + 1; // Revert rotation if it collides
    }
}
fn rotate_piece_counter_clockwise(piece: &mut Piece , &mut board: &mut [[i32; WIDTH]; HEIGHT]) {
    piece.orientation = (piece.orientation + 2) % 4 + 1;
    if move_piece(&piece, 0 , 0 , &board){
        //
    } else {
        piece.orientation = piece.orientation % 4 + 1; // Revert rotation if it collides
    }
}

fn _log_to_file(message: &str) {
    use std::fs::OpenOptions;
    use std::io::Write;

    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open("game_log.txt")
        .expect("Failed to open log file");

    writeln!(file, "{}", message).expect("Failed to write to log file");
}
// sees where the pieces can drop for hard drops and outlines
fn add_hint(piece: &Piece, board: &mut [[i32; WIDTH]; HEIGHT]){
    // remove old hint 
    for i in 0..HEIGHT {
        for j in 0..WIDTH {
            if board[i][j] >= 57  { // Check if the cell is part of the falling piece
                board[i][j] = 0;
            }
        }
    }


    let mut drop_y = 0;
    for i in 0..HEIGHT {
        if !move_piece(piece, 0, i as isize, board) {
            drop_y = i - 1; // Last valid position
            break;
        }
    }
    // code stolen from render_piece
    for i in 0..4 {
        for j in 0..4 {
            if piece.shape[piece.orientation - 1 ][i][j] != 0 {
                let board_x = piece.x + j;
                let board_y = piece.y + i + drop_y;
                if board_y <= HEIGHT && board_x <= WIDTH {
                    board[board_y][board_x] = piece.color_num * 57; // I multiply it by 57 to indicate to board rendering shite that it's a hint 
                }
            }
        }
    }
}

fn check_fail(board: &[[i32; WIDTH]; HEIGHT]) -> bool{
    for i in 0..WIDTH{
        if board[0][i] != 0 && board[0][i] < 8{
            return true;
        }
    }
    return false;
}

fn hard_drop(piece: &Piece, board: &mut [[i32; WIDTH]; HEIGHT]) -> usize{
    let mut drop_y = 0;
    for i in 0..HEIGHT {
        if !move_piece(piece, 0, i as isize, board) {
            drop_y = i - 1; // Last valid position
            break;
        }
    }
    drop_y
}
fn hold_piece(current_piece: &mut Piece, board: &mut [[i32; WIDTH]; HEIGHT],hold_slot: &mut Option<Piece>,mut bag: &mut Vec<char>) {
    if hold_slot.is_none() {
        *hold_slot = Some(current_piece.clone());
        *current_piece = Piece::new(&choose_random_piece(&mut bag));
    } else {
        // Take the hold_piece out, replacing it with current
        let mut temp = hold_slot.take().unwrap();  // take() moves the value out safely
        std::mem::swap(&mut temp, current_piece);  // swap the temp with current
        *hold_slot = Some(temp);  // put temp back into hold
    }
}

