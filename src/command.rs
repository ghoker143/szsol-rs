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
/// All commands a player can issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Move the top card (or a stack starting at `stack_start`) from a column
    /// to another column.
    /// `stack_start`: index from the **top** of the column (0 = top card).
    ColumnToColumn {
        src: usize,
        stack_start: usize,
        dst: usize,
    },
    /// Move the top card of a column to a free cell.
    ColumnToFreeCell { src_col: usize, dst_cell: usize },
    /// Move the card in a free cell to a column.
    FreeCellToColumn { src_cell: usize, dst_col: usize },
    /// Move the top card of a column to the foundation (auto-detects flower/numbered).
    ColumnToFoundation { src: usize },
    /// Move the card in a free cell to the foundation.
    FreeCellToFoundation { src_cell: usize },
    /// Merge all four exposed dragons of a suit.
    MergeDragons { suit: crate::card::Suit },
    /// Undo the last move (optional, not yet implemented).
    Undo,
    /// Run the solver.
    Solve,
    /// Quit the game.
    Quit,
    /// Give up and start a new game.
    NewGame,
    /// Print help.
    Help,
}

/// Parse a single line of text input into a `Command`.
///
/// Moves use source and destination keys, optionally with a count (`3+2 5`)
/// or the longest stack accepted by the destination (`3*5`).
pub fn parse_command(input: &str, board: &crate::board::Board) -> Result<Command, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("Empty input".to_string());
    }

    let tokens: Vec<&str> = input.split_whitespace().collect();
    if let [src, dst] = tokens.as_slice()
        && let Some((col, count)) = src.split_once('+')
    {
        let count = count
            .parse::<usize>()
            .ok()
            .filter(|&n| n > 0)
            .ok_or("Use a positive card count")?;
        return Ok(Command::ColumnToColumn {
            src: parse_col_idx(col)?,
            stack_start: count - 1,
            dst: parse_col_idx(dst)?,
        });
    }
    let short = tokens.concat().to_ascii_lowercase();
    match short.as_bytes() {
        [s @ b'0'..=b'7', d @ b'0'..=b'7'] => {
            return Ok(Command::ColumnToColumn {
                src: (s - b'0') as usize,
                stack_start: 0,
                dst: (d - b'0') as usize,
            });
        }
        [s @ b'0'..=b'7', b'*', d @ b'0'..=b'7'] => {
            let (src, dst) = ((s - b'0') as usize, (d - b'0') as usize);
            let len = board.columns[src].len();
            let start = (0..len)
                .find(|&i| board.check_stack(src, i, dst).is_ok())
                .ok_or("No stack fits this destination")?;
            return Ok(Command::ColumnToColumn {
                src,
                stack_start: len - start - 1,
                dst,
            });
        }
        [s @ b'0'..=b'7', d @ b'a'..=b'c'] => {
            return Ok(Command::ColumnToFreeCell {
                src_col: (s - b'0') as usize,
                dst_cell: (d - b'a') as usize,
            });
        }
        [s @ b'a'..=b'c', d @ b'0'..=b'7'] => {
            return Ok(Command::FreeCellToColumn {
                src_cell: (s - b'a') as usize,
                dst_col: (d - b'0') as usize,
            });
        }
        [s @ b'0'..=b'7', b'f'] => {
            return Ok(Command::ColumnToFoundation {
                src: (s - b'0') as usize,
            });
        }
        [s @ b'a'..=b'c', b'f'] => {
            return Ok(Command::FreeCellToFoundation {
                src_cell: (s - b'a') as usize,
            });
        }
        _ => {}
    }

    use crate::card::Suit;
    match input.to_ascii_lowercase().as_str() {
        "dr" => Ok(Command::MergeDragons { suit: Suit::Red }),
        "dg" => Ok(Command::MergeDragons { suit: Suit::Green }),
        "db" => Ok(Command::MergeDragons { suit: Suit::Black }),
        "undo" | "u" => Ok(Command::Undo),
        "solve" | "s" => Ok(Command::Solve),
        "new" | "n" => Ok(Command::NewGame),
        "quit" | "q" | "exit" => Ok(Command::Quit),
        "help" | "h" | "?" => Ok(Command::Help),
        _ => Err(format!(
            "Unknown command '{}'. Type 'help' for help.",
            tokens[0]
        )),
    }
}

fn parse_col_idx(s: &str) -> Result<usize, String> {
    let n: usize = s
        .parse()
        .map_err(|_| format!("'{}' is not a valid column index", s))?;
    if n >= crate::board::NUM_COLUMNS {
        return Err(format!(
            "Column index {} out of range (0–{})",
            n,
            crate::board::NUM_COLUMNS - 1
        ));
    }
    Ok(n)
}
