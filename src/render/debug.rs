// use std::io;
// use std::io::Write;
// use std::thread::sleep;
// use grid::Grid;
// use crate::cell::Cell;
//
// const ANIMATION_DELAY: u64 = 10;
//
// pub fn render_stdout(grid: &Grid<Cell<u8>>, flush: bool) {
//         let width = grid.cols();
//         for (i, cell) in grid.iter().enumerate() {
//             match &cell.tile {
//                 Some(tile) => match tile.texture {
//                     9 => print!("{:<2}", "--"),
//                     1 => print!("{:<2}", "░░"),
//                     2 => print!("{:<2}", "▒▒"),
//                     3 => print!("{:<2}", "▓▓"),
//                     4 => print!("{:<2}", "██"),
//                     _ => print!("{:<2}", "??"),
//                 },
//                 None => {
//                     if cell.entropy > 99 {
//                         print!("{:<2}", "  ");
//                     } else {
//                         print!("{:<2}", cell.possibilities.len());
//                     }
//                 }
//             }
//
//             if (i + 1) % width == 0 {
//                 println!();
//             }
//
//             io::stdout().flush().unwrap();
//         }
//
//         if flush {
//             println!();
//             io::stdout().flush().unwrap();
//             sleep(std::time::Duration::from_millis(ANIMATION_DELAY));
//             // clear debug output
//             print!("\x1B[2J");
//         }
// }
