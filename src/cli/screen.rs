use super::{
    Line,
    moves::{Choices, location, preview},
    style::{self, Ink, Ink::*},
};
use crate::{
    board::{Board, FreeCellState, Location, Location::*},
    card::{Card, Suit},
    renderer::CliRenderer,
};
use crossterm::terminal;
use std::io::{self, Write};

fn height(board: &Board) -> usize {
    board.columns.iter().map(Vec::len).max().unwrap_or(0)
}

pub fn fits(board: &Board) -> bool {
    terminal::size().is_ok_and(|(w, h)| w >= 50 && h as usize >= height(board) + 9)
}

#[derive(Default)]
pub struct Screen {
    rows: Vec<String>,
}

fn card(c: Card, reverse: bool) -> String {
    if reverse {
        format!("\x1b[30;107m[{}]\x1b[0m", c.label())
    } else {
        format!(
            "{}{}{}",
            Muted.paint("["),
            CliRenderer.card_str(c),
            Muted.paint("]")
        )
    }
}

pub(super) fn layout(board: &Board, wins: usize, line: &Line, blink: bool) -> Vec<String> {
    let p = preview(board, &line.text);
    let selected = |loc: Location, depth: usize| {
        blink
            && p.selection
                .is_some_and(|s| s.src == loc && s.depth == depth)
    };
    let mark = |loc: Location, normal: String| {
        if p.destination == Some(loc) {
            if p.error.is_some() {
                return normal;
            }
            if let Some(c) = p.selection.and_then(|s| s.cards(board).first()) {
                return Muted.paint(&format!("({})", c.label()));
            }
        }
        normal
    };
    let heading = |loc: Location, label: &str| {
        if p.destination == Some(loc) && p.error.is_some() {
            Red.paint(label)
        } else if p.destination == Some(loc) {
            Active.paint(label)
        } else if p.selection.is_some_and(|s| s.src == loc) {
            Selected.paint(label)
        } else if p.destination.is_none()
            && p.error.is_none()
            && !line.text.contains('*')
            && p.selection.is_some_and(|s| s.legal(board, loc))
        {
            Target.paint(label)
        } else {
            match loc {
                Foundation(s) => Ink::suit(s),
                Flower => Violet,
                FreeCell(_) => Cyan,
                Column(_) => Blue,
            }
            .paint(label)
        }
    };
    let cells_header = [
        heading(FreeCell(0), "a"),
        heading(FreeCell(1), "b"),
        heading(FreeCell(2), "c"),
    ]
    .join("     ");
    let suits = Suit::ALL
        .map(|s| heading(Foundation(s), s.symbol()))
        .join("     ");
    let seed = format!("#{}", board.seed);
    let score = format!("W:{wins}");
    let gap = 46usize.saturating_sub(10 + seed.len() + score.len());
    let mut rows = vec![
        format!(
            "{}  {}{}{}",
            Cyan.paint("SHENZHEN"),
            Muted.paint(&seed),
            " ".repeat(gap),
            Gold.paint(&score)
        ),
        format!(
            " {cells_header}           {}    {suits}",
            heading(Flower, "FL")
        ),
    ];
    let mut cells = Vec::new();
    for (i, fc) in board.free_cells.iter().enumerate() {
        cells.push(mark(
            FreeCell(i),
            match fc {
                FreeCellState::Card(c) => card(*c, selected(FreeCell(i), 0)),
                FreeCellState::Empty => Muted.paint("[  ]"),
                FreeCellState::DragonLocked(s) => style::locked(*s),
            },
        ));
    }
    cells.push("    ".into());
    cells.push(mark(
        Flower,
        if board.flower_placed {
            card(Card::Flower, false)
        } else {
            Muted.paint("[  ]")
        },
    ));
    for (s, n) in Suit::ALL.into_iter().zip(board.foundations) {
        cells.push(mark(
            Foundation(s),
            if n == 0 {
                Muted.paint("[  ]")
            } else {
                card(Card::Numbered(s, n), false)
            },
        ));
    }
    rows.push(cells.join("  "));
    rows.push(String::new());
    let columns = (0..board.columns.len())
        .map(|i| heading(Column(i), &i.to_string()))
        .collect::<Vec<_>>();
    rows.push(format!(" {}", columns.join("     ")));
    rows.push(Muted.paint("----  ----  ----  ----  ----  ----  ----  ----"));
    for r in 0..=height(board) {
        let mut row = Vec::new();
        for (i, col) in board.columns.iter().enumerate() {
            row.push(if let Some(c) = col.get(r) {
                card(*c, selected(Column(i), col.len() - 1 - r))
            } else if r == col.len() {
                mark(Column(i), "    ".into())
            } else {
                "    ".into()
            });
        }
        rows.push(row.join("  "));
    }
    rows
}

fn prompt(text: &str, ghost: &str, error: bool) -> String {
    let prefix = if error { Red } else { Green }.paint(">");
    let is_move = text.chars().next().and_then(location).is_some();
    let input = if error {
        Red.paint(text)
    } else if is_move {
        let (source, rest) = text.split_at(1);
        let split = if rest.starts_with('+') {
            rest.find(' ').unwrap_or(rest.len())
        } else {
            usize::from(rest.starts_with('*'))
        };
        format!(
            "{}{}{}",
            Cyan.paint(source),
            Gold.paint(&rest[..split]),
            Green.paint(&rest[split..])
        )
    } else {
        let (name, args) = text.split_at(text.find(' ').unwrap_or(text.len()));
        format!("{}{}", Blue.paint(name), Cyan.paint(args))
    };
    format!("{prefix} {input}{}", Muted.paint(ghost))
}

pub(super) fn dragon_status(board: &Board) -> String {
    Suit::ALL
        .map(|s| {
            let state = if board.free_cells.contains(&FreeCellState::DragonLocked(s)) {
                "done".to_owned()
            } else {
                format!(
                    "{}/4{}",
                    board.count_exposed_dragons(s),
                    if board.can_merge_dragons(s) { "+" } else { "" }
                )
            };
            Ink::suit(s).paint(&format!("{} {state}", s.symbol()))
        })
        .join("   ")
}

impl Screen {
    // The real terminal cursor stays on the prompt. Only changed rows are repainted.
    fn paint(&mut self, rows: Vec<String>, caret: usize) -> io::Result<()> {
        let mut out = io::stdout().lock();
        if self.rows.is_empty() {
            write!(out, "{}", rows.join("\r\n"))?
        } else {
            for (i, (old, new)) in self.rows.iter().zip(&rows).enumerate() {
                if old == new {
                    continue;
                }
                let up = rows.len() - 1 - i;
                if up > 0 {
                    write!(out, "\x1b[{up}A")?
                }
                write!(out, "\r\x1b[2K{new}")?;
                if up > 0 {
                    write!(out, "\x1b[{up}B")?
                }
            }
        }
        write!(out, "\r\x1b[{}C", caret + 2)?;
        out.flush()?;
        self.rows = rows;
        Ok(())
    }

    pub fn reset(&mut self) -> io::Result<()> {
        self.rows.clear();
        let mut out = io::stdout().lock();
        write!(out, "\x1b[0m\r\n")?;
        out.flush()
    }

    pub fn finish(&mut self, board: &Board, wins: usize, line: &Line) -> io::Result<()> {
        let mut rows = layout(board, wins, &Line::default(), false);
        rows.push(String::new());
        let width = terminal::size()?.0.saturating_sub(3) as usize;
        rows.push(prompt(&line.text[..line.text.len().min(width)], "", false));
        self.paint(rows, 0)?;
        self.reset()
    }

    pub fn draw(
        &mut self,
        board: &Board,
        wins: usize,
        line: &Line,
        choices: &Choices,
        blink: bool,
    ) -> io::Result<bool> {
        let mut rows = layout(board, wins, line, blink);
        let p = preview(board, &line.text);
        let opts = choices.matching(line.prefix());
        let width = terminal::size()?.0.saturating_sub(3) as usize;
        let mut status = String::new();
        let error = line.error.as_ref().or(p.error.as_ref());
        if let Some(err) = error {
            status = format!("! {err}");
            status.truncate(width);
            status = Red.paint(&status);
        } else if let Some((_, idx)) = &line.cycle {
            let start = idx / 4 * 4;
            status = opts
                .iter()
                .enumerate()
                .skip(start)
                .take(4)
                .map(|(i, s)| {
                    if i == *idx {
                        Selected.paint(&format!("[{s}]"))
                    } else {
                        Blue.paint(s)
                    }
                })
                .collect::<Vec<_>>()
                .join(" ");
        } else if let Some(sel) = p.selection {
            let mut cards = sel
                .cards(board)
                .iter()
                .map(|c| c.label())
                .collect::<Vec<_>>()
                .join(" ");
            let targets = if let Some(dst) = p.destination {
                board
                    .card_at(dst)
                    .map(|c| c.label())
                    .unwrap_or_else(|| line.text.chars().last().unwrap().to_string())
            } else {
                opts.iter()
                    .filter_map(|s| s.chars().last())
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let (color, mut targets) = if targets.is_empty() {
                (Gold, "no legal target".into())
            } else {
                (Green, targets)
            };
            cards.truncate(width.saturating_sub(4));
            targets.truncate(width.saturating_sub(cards.len() + 4));
            status = format!(
                "{} {} {}",
                Cyan.paint(&cards),
                Muted.paint("->"),
                color.paint(&targets)
            );
        } else if line.text == "d" {
            status = dragon_status(board);
        }
        rows.push(status);
        let start = line.caret.saturating_sub(width);
        let text = &line.text[start..line.text.len().min(start + width)];
        let ghost = if error.is_none()
            && opts.len() == 1
            && !line.text.is_empty()
            && line.caret == line.text.len()
        {
            opts[0].strip_prefix(&line.text).unwrap_or("")
        } else {
            ""
        };
        rows.push(prompt(
            text,
            &ghost[..ghost.len().min(width - text.len())],
            error.is_some(),
        ));
        self.paint(rows, line.caret - start)?;
        Ok(p.selection.is_some())
    }
}
