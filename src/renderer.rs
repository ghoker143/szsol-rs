/*
 * szsol-rs
 * Copyright (C) 2026 ghoker143
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * RELICENSING NOTICE:
 * This project was originally released under the MIT License. As of March 2026, 
 * the sole copyright holder (ghoker143) has officially transitioned the 
 * entire project and its history to the GNU General Public License v3.0.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
/// Trait that abstracts the rendering layer.
///
/// Implement this trait for:
/// - `CliRenderer` – plain terminal output (current implementation)
/// - `TuiRenderer` – ratatui-based full-screen TUI (future)
pub trait Renderer {
    /// Render the full game board.
    fn render(&mut self, board: &crate::board::Board);
    /// Display an informational message.
    fn info(&mut self, msg: &str);
    /// Display an error message.
    fn error(&mut self, msg: &str);
    /// Display the help text.
    fn help(&mut self);
    /// Display the win screen.
    fn win(&mut self);
    /// Display the active dynamic dashboard with titles.
    fn render_header(&mut self, total_wins: usize, seed: u64);

    /// Deliver events produced by board mutations to the renderer.
    /// The default no-op is used by `CliRenderer` (events are never animated).
    fn push_events(&mut self, _events: Vec<crate::event::GameEvent>) {}

    fn tick(&mut self) {}

}


// ---------------------------------------------------------------------------
// CLI Renderer
// ---------------------------------------------------------------------------

/// A simple ANSI-color CLI renderer.
pub struct CliRenderer;

impl CliRenderer {
    pub fn new() -> Self {
        CliRenderer
    }

    pub(crate) fn card_str(&self, card: crate::card::Card) -> String {
        use crate::cli::style::Ink;
        card.suit().map_or(Ink::Violet, Ink::suit).paint(&card.label())
    }

    fn freecell_str(&self, fc: &crate::board::FreeCellState) -> String {
        use crate::board::FreeCellState;
        match fc {
            FreeCellState::Empty => "[  ]".to_string(),
            FreeCellState::Card(c) => format!("[{}]", self.card_str(*c)),
            FreeCellState::DragonLocked(s) => crate::cli::style::locked(*s),
        }
    }
}

impl Renderer for CliRenderer {
    fn render(&mut self, board: &crate::board::Board) {
        use crate::card::Suit;

        println!();
        println!("\n  Seed: {}", board.seed);
        // ---- Top row: free cells | flower | foundations ----
        // Free cells (0–2)
        print!("  FREE CELLS:  ");
        for (i, fc) in board.free_cells.iter().enumerate() {
            print!("{}: {}  ", (b'a' + i as u8) as char, self.freecell_str(fc));
        }

        // Flower slot
        if board.flower_placed {
            print!("  FLOWER: [{}]  ", self.card_str(crate::card::Card::Flower));
        } else {
            print!("  FLOWER: [  ]  ");
        }

        // Foundations
        print!("  FOUND: ");
        for suit in &[Suit::Red, Suit::Green, Suit::Black] {
            let idx = match suit {
                Suit::Red => 0,
                Suit::Green => 1,
                Suit::Black => 2,
            };
            let v = board.foundations[idx];
            if v == 0 {
                print!("{}[--] ", suit.symbol());
            } else {
                let card = crate::card::Card::Numbered(*suit, v);
                print!("{}[{}] ", suit.symbol(), self.card_str(card));
            }
        }
        println!();

        // ---- Column indices header ----
        println!();
        print!("  COL:   ");
        for i in 0..crate::board::NUM_COLUMNS {
            print!("  {:^4}", i);
        }
        println!();

        // ---- Tableau ----
        // Find the longest column
        let max_len = board.columns.iter().map(|c| c.len()).max().unwrap_or(0);

        for row in 0..max_len {
            print!("  {:>3}:   ", row);
            for col in &board.columns {
                if row < col.len() {
                    print!(" [{}] ", self.card_str(col[row]));
                } else {
                    print!("  ..  ");
                }
            }
            println!();
        }

        if max_len == 0 {
            println!("  (all columns empty)");
        }

        println!();
    }

    fn info(&mut self, msg: &str) {
        println!("{} {}", crate::cli::style::Ink::Cyan.paint("[INFO]"), msg);
    }

    fn error(&mut self, msg: &str) {
        println!("{} {}", crate::cli::style::Ink::Red.paint("[ERR ]"), msg);
    }

    fn render_header(&mut self, total_wins: usize, seed: u64) {
        let title = if total_wins == 0 {
             "【来面试的】"
        } else if total_wins < 10 {
             "【带薪如厕生】"
        } else if total_wins < 25 {
             "【划水工程师】"
        } else if total_wins < 50 {
             "【工位地缚灵】"
        } else if total_wins < 100 {
             "【需求粉碎机】"
        } else {
             "【摸鱼仙人】"
        };
        // Line 1: `    Wins: 0000 |  Seed: 12345678901234567890`
        let wins_str = format!("{:<4}", total_wins);
        let seed_str = format!("{:<20}", seed);
        
        let rank_str = format!("Rank: {}", title);
        // Calculate display width: English/spaces = 1, Chinese = 2
        // "Rank: " is 6 chars. Title is full-width (each char is 2 wide)
        let rank_display_width = 6 + title.chars().count() * 2;
        let rank_padding = 52usize.saturating_sub(4 + rank_display_width); 

        if total_wins < 100 {
            println!(
                "\n┌────────────────────────────────────────────────────┐\n\
                 │           SHENZHEN I/O: SOLITAIRE                  │\n\
                 │    Wins: {} |  Seed: {}        │\n\
                 │    {}{}│\n\
                 └────────────────────────────────────────────────────┘",
                wins_str, seed_str, rank_str, " ".repeat(rank_padding)
            );
        } else {
            let padding = " ".repeat(40_usize.saturating_sub(rank_display_width) / 2);
            let banner = format!(
                "\n\
                 /// KERNEL PANIC: TOO MUCH FREE TIME ///\n\
                 ========================================\n\
                     [!] EMPLOYEE OF THE MONTH [!]\n\
                 Wins: {:<4} | Seed: {:<15}\n\
                 {}{}\n\
                 ========================================",
                 total_wins, seed, padding, rank_str
            );
            println!("{}", crate::cli::style::Ink::Green.paint(&banner));
        }
    }

    fn help(&mut self) {
        use crate::cli::style::{Ink, locked};
        use crate::card::Suit;
        let commands = Ink::Cyan.paint("COMMANDS");
        let keys = Ink::Cyan.paint("KEYS");
        let completed = Suit::ALL.map(locked).join(" ");
        println!(
            r#"
{commands}
----------------------------------------------
35          move from column 3 to 5
3+2 5       move 2 cards from 3 to 5
3*5         move the longest legal stack
3a  a5      store or retrieve a card (a, b, c)
3f  af      send to foundation
dr  dg  db  merge red, green or black dragons
d           progress   {completed} done
u undo    s solve   n new    q quit   ? help

{keys}
Tab / Shift-Tab    cycle legal moves
Left / Right       select source on empty line
Up / Down          3 or 3+ to adjust stack
                   empty prompt for history
Space              choose target while navigating
Enter              confirm     Esc  cancel

Stack down by one in a different suit. Build
foundations from 1 to 9. Safe cards and FL move
automatically. Merge four exposed dragons of one
suit to lock a free cell and clear those dragons.
"#
        );
    }

    fn win(&mut self) {
        let banner = crate::cli::style::Ink::Gold.paint(
            "\n\
            \n  ██╗    ██╗ ██████╗ ███╗   ██╗██╗\
            \n  ██║    ██║██╔═══██╗████╗  ██║██║\
            \n  ██║ █╗ ██║██║   ██║██╔██╗ ██║██║\
            \n  ██║███╗██║██║   ██║██║╚██╗██║╚═╝\
            \n  ╚███╔███╔╝╚██████╔╝██║ ╚████║██╗\
            \n   ╚══╝╚══╝  ╚═════╝ ╚═╝  ╚═══╝╚═╝\
            \n"
        );
        println!("{banner}\n  Congratulations! You solved it!  Type 'new' for another game.\n");
    }
}
