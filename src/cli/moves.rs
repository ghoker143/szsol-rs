use crate::board::{Board, Location, Location::*};
use crate::card::{Card, Suit};
use crate::command::{Command, parse_command};

pub const SOURCES: &str = "01234567abc";

pub fn location(key: char) -> Option<Location> {
    match key {
        '0'..='7' => Some(Column(key as usize - '0' as usize)),
        'a'..='c' => Some(FreeCell(key as usize - 'a' as usize)),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Selection {
    pub src: Location,
    pub depth: usize,
}

impl Selection {
    pub fn cards(self, board: &Board) -> &[Card] {
        match self.src {
            Column(i) if self.depth < board.columns[i].len() => {
                let col = &board.columns[i];
                &col[col.len() - 1 - self.depth..]
            }
            FreeCell(i) => match &board.free_cells[i] {
                crate::board::FreeCellState::Card(c) => std::slice::from_ref(c),
                _ => &[],
            },
            _ => &[],
        }
    }

    fn target(self, board: &Board, key: char) -> Option<Location> {
        if key == 'f' {
            return match board.card_at(self.src)? {
                Card::Numbered(s, _) => Some(Foundation(s)),
                Card::Flower => Some(Flower),
                _ => None,
            };
        }
        location(key)
    }

    pub fn legal(self, board: &Board, dst: Location) -> bool {
        match (self.src, dst) {
            (Column(i), Column(j)) => {
                let n = board.columns[i].len();
                self.depth < n && board.check_stack(i, n - 1 - self.depth, j).is_ok()
            }
            (_, Foundation(_) | Flower) => {
                self.depth == 0
                    && self.target(board, 'f') == Some(dst)
                    && board.can_move_to_foundation(self.src)
            }
            (FreeCell(_), FreeCell(_)) => false,
            _ => self.depth == 0 && board.can_move(self.src, dst),
        }
    }
}

#[derive(Default)]
pub struct Preview {
    pub selection: Option<Selection>,
    pub destination: Option<Location>,
    pub error: Option<String>,
}

// Keep a source visible while the destination is still being edited.
pub fn preview(board: &Board, input: &str) -> Preview {
    use Command::*;
    let pair = match parse_command(input, board) {
        Ok(ColumnToColumn {
            src,
            stack_start,
            dst,
        }) => Some((Column(src), stack_start, Some(Column(dst)))),
        Ok(ColumnToFreeCell { src_col, dst_cell }) => {
            Some((Column(src_col), 0, Some(FreeCell(dst_cell))))
        }
        Ok(FreeCellToColumn { src_cell, dst_col }) => {
            Some((FreeCell(src_cell), 0, Some(Column(dst_col))))
        }
        Ok(ColumnToFoundation { src }) => Some((Column(src), 0, None)),
        Ok(FreeCellToFoundation { src_cell }) => Some((FreeCell(src_cell), 0, None)),
        Ok(MergeDragons { suit }) if !board.can_merge_dragons(suit) => {
            return Preview {
                error: Some("Cannot merge these dragons".into()),
                ..Default::default()
            };
        }
        _ => None,
    };
    if let Some((src, depth, dst)) = pair {
        let sel = Selection { src, depth };
        let destination = dst.or_else(|| sel.target(board, 'f'));
        let error = if sel.cards(board).is_empty() {
            Some("No cards selected".into())
        } else if !destination.is_some_and(|d| sel.legal(board, d)) {
            let label = destination
                .and_then(|d| board.card_at(d))
                .map(|c| c.label())
                .unwrap_or_else(|| input.trim().chars().last().unwrap().to_string());
            Some(format!(
                "Cannot move {} to {label}",
                sel.cards(board)[0].label()
            ))
        } else {
            None
        };
        return Preview {
            selection: Some(sel),
            destination,
            error,
        };
    }
    let mut p = Preview::default();
    let source = input.trim();
    let Some(src) = source.chars().next().and_then(location) else {
        return p;
    };
    let suffix = &source[1..];
    let depth = match suffix {
        "" | "+" => 0,
        "*" => match src {
            // Before a target is known, each connected pair adds one card above the top.
            Column(i) => board.columns[i]
                .windows(2)
                .rev()
                .take_while(|pair| pair[1].can_stack_on(pair[0]))
                .count(),
            _ => 0,
        },
        s if s.starts_with('+') => s[1..]
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .unwrap_or(usize::MAX),
        _ => {
            p.error = Some("Invalid destination".into());
            0
        }
    };
    let sel = Selection { src, depth };
    if sel.cards(board).is_empty() {
        p.error = Some("No cards selected".into())
    }
    p.selection = Some(sel);
    p
}

// Generate legal moves once per turn, then filter as the player types.
pub struct Choices {
    short: Vec<String>,
}

impl Choices {
    pub fn new(board: &Board) -> Self {
        let mut short = Vec::new();
        for key in SOURCES.chars() {
            let src = location(key).unwrap();
            let len = match src {
                Column(i) => board.columns[i].len(),
                _ => 1,
            };
            let mut auto = Vec::new();
            for depth in 0..len {
                let sel = Selection { src, depth };
                for d in SOURCES.chars().chain(['f']) {
                    let Some(dst) = sel.target(board, d) else {
                        continue;
                    };
                    if !sel.legal(board, dst) {
                        continue;
                    }
                    if let (Column(_), Column(_)) = (src, dst) {
                        if !auto.contains(&d) {
                            auto.push(d)
                        }
                        short.push(format!("{key}+{} {d}", depth + 1));
                    }
                    if depth == 0 {
                        short.push(format!("{key}{d}"));
                    }
                }
            }
            for d in auto {
                short.push(format!("{key}*{d}"))
            }
        }
        for suit in Suit::ALL {
            if board.can_merge_dragons(suit) {
                let key = suit.symbol().to_lowercase();
                short.push(format!("d{key}"));
            }
        }
        Self { short }
    }

    pub fn matching(&self, text: &str) -> Vec<String> {
        let mut result = Vec::new();
        if !text.is_empty() {
            for word in ["undo", "solve", "new", "quit", "exit", "help"] {
                if word.starts_with(text) {
                    result.push(word.into())
                }
            }
        }
        let compact = if text.contains('+') {
            text.to_string()
        } else {
            text.replace(' ', "")
        };
        for s in &self.short {
            if s.starts_with(&compact)
                && (s.len() == 2
                    || text.contains(['+', '*'])
                    || (text.is_empty() && s.contains('+') && !s.contains("+1 ")))
            {
                result.push(s.clone())
            }
        }
        result
    }
}
