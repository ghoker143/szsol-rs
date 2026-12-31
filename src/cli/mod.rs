mod moves;
mod screen;
pub(crate) mod style;
#[cfg(test)]
mod tests;

use crate::{
    board::{Board, Location},
    command::parse_command,
};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    terminal,
};
use moves::{Choices, SOURCES, location, preview};
use std::{
    io::{self, IsTerminal},
    time::{Duration, Instant},
};

#[derive(Default)]
pub struct Editor {
    history: Vec<String>,
}

struct Raw;
impl Drop for Raw {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}

#[derive(Default)]
struct Line {
    text: String,
    caret: usize,
    cycle: Option<(String, usize)>,
    navigating: bool,
    history_index: usize,
    draft: String,
    error: Option<String>,
}

impl Line {
    fn set(&mut self, text: String) {
        self.caret = text.len();
        self.text = text;
    }

    fn prefix(&self) -> &str {
        self.cycle.as_ref().map_or(&self.text, |(base, _)| base)
    }

    fn cycle(&mut self, choices: &Choices, back: bool) {
        let opts = choices.matching(self.prefix());
        if opts.is_empty() {
            self.error = Some("No legal completion".into());
            return;
        }
        let i = match &self.cycle {
            Some((_, i)) if back => (*i + opts.len() - 1) % opts.len(),
            Some((_, i)) => (*i + 1) % opts.len(),
            None if back => opts.len() - 1,
            None => 0,
        };
        self.cycle = Some((self.prefix().to_owned(), i));
        self.set(opts[i].clone());
    }

    fn navigate(&mut self, board: &Board, back: bool) {
        self.navigating = true;
        let current = self.text.chars().next().and_then(|c| SOURCES.find(c));
        for offset in 1..=SOURCES.len() {
            let i = if back {
                current.unwrap_or(0) + SOURCES.len() - offset
            } else {
                current.map_or(offset - 1, |i| i + offset)
            } % SOURCES.len();
            let key = SOURCES.as_bytes()[i] as char;
            if board.card_at(location(key).unwrap()).is_some() {
                self.set(key.to_string());
                break;
            }
        }
    }

    fn selecting_stack(&self) -> bool {
        if self.cycle.is_some() {
            return false;
        }
        match self.text.trim().as_bytes() {
            [b'0'..=b'7'] | [b'0'..=b'7', b'*'] => true,
            [b'0'..=b'7', b'+', count @ ..] => count.iter().all(u8::is_ascii_digit),
            _ => false,
        }
    }

    fn stack(&mut self, board: &Board, more: bool) {
        let Some(sel) = preview(board, &self.text).selection else {
            return;
        };
        if let Location::Column(i) = sel.src {
            let count = if more {
                sel.depth.saturating_add(2)
            } else {
                sel.depth.max(1)
            };
            if let Some(start) = board.columns[i].len().checked_sub(count)
                && board.stack_len(i, start) == count
            {
                self.set(if count == 1 {
                    i.to_string()
                } else {
                    format!("{i}+{count} ")
                });
            } else if more && !board.columns[i].is_empty() {
                self.error = Some("Cannot extend this stack".into());
            }
        }
    }

    fn key(
        &mut self,
        k: KeyEvent,
        board: &Board,
        choices: &Choices,
        history: &[String],
    ) -> Option<String> {
        use KeyCode::*;
        self.error = None;
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        match k.code {
            Char('c' | 'd') if ctrl => return Some("q".into()),
            Char('u') if ctrl => *self = Self::default(),
            Tab | BackTab => self.cycle(
                choices,
                k.code == BackTab || k.modifiers.contains(KeyModifiers::SHIFT),
            ),
            Left | Right if self.navigating && self.cycle.is_some() => {
                self.cycle(choices, k.code == Left)
            }
            Left | Right if self.text.is_empty() || self.navigating => {
                self.navigate(board, k.code == Left)
            }
            Up | Down if self.selecting_stack() => self.stack(board, k.code == Up),
            Up | Down if !self.navigating => {
                if self.history_index == 0 {
                    self.draft = self.text.clone()
                }
                self.history_index = if k.code == Up {
                    (self.history_index + 1).min(history.len())
                } else {
                    self.history_index.saturating_sub(1)
                };
                self.set(
                    history
                        .get(history.len() - self.history_index)
                        .unwrap_or(&self.draft)
                        .clone(),
                );
                self.cycle = None;
            }
            Enter | Char(' ') if self.navigating && self.cycle.is_none() => {
                self.cycle(choices, false)
            }
            Enter => {
                let mut text = self.text.trim().to_owned();
                if parse_command(&text, board).is_err() {
                    let opts = choices.matching(&text);
                    if opts.len() == 1 && preview(board, &text).selection.is_some() {
                        text = opts[0].clone();
                    }
                }
                match parse_command(&text, board) {
                    Err(e) => self.error = Some(e),
                    Ok(_) => {
                        if let Some(e) = preview(board, &text).error {
                            self.error = Some(e)
                        } else {
                            return Some(text);
                        }
                    }
                }
            }
            Esc | Backspace if self.cycle.is_some() => {
                let (base, _) = self.cycle.take().unwrap();
                self.set(base)
            }
            Esc => *self = Self::default(),
            Left => self.caret = self.caret.saturating_sub(1),
            Right if self.caret == self.text.len() => {
                if choices.matching(&self.text).len() == 1 {
                    self.cycle(choices, false)
                }
            }
            Right => self.caret += 1,
            Home => self.caret = 0,
            End => self.caret = self.text.len(),
            Backspace if self.navigating => *self = Self::default(),
            Backspace if self.caret > 0 => {
                self.caret -= 1;
                self.text.remove(self.caret);
            }
            Delete if self.caret < self.text.len() => {
                self.cycle = None;
                self.text.remove(self.caret);
            }
            Char(c) if !ctrl && (c.is_ascii_graphic() || c == ' ') => {
                self.cycle = None;
                self.navigating = false;
                self.text.insert(self.caret, c.to_ascii_lowercase());
                self.caret += 1;
            }
            _ => {}
        }
        None
    }
}

impl Editor {
    pub fn read(&mut self, board: &Board, wins: usize) -> io::Result<Option<String>> {
        if !io::stdin().is_terminal()
            || !io::stdout().is_terminal()
            || std::env::var("TERM").is_ok_and(|t| t == "dumb")
            || !screen::fits(board)
            || terminal::enable_raw_mode().is_err()
        {
            return Ok(None);
        }
        let _guard = Raw;
        let choices = Choices::new(board);
        let mut line = Line::default();
        let mut screen = screen::Screen::default();
        let interval = Duration::from_millis(500);
        let mut blink = true;
        let mut deadline = Instant::now() + interval;
        loop {
            let active = screen.draw(board, wins, &line, &choices, blink)?;
            if active && !event::poll(deadline.saturating_duration_since(Instant::now()))? {
                blink = !blink;
                deadline = Instant::now() + interval;
                continue;
            }
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    if let Some(text) = line.key(key, board, &choices, &self.history) {
                        line.set(text.clone());
                        screen.finish(board, wins, &line)?;
                        if self.history.last() != Some(&text) {
                            self.history.push(text.clone())
                        }
                        return Ok(Some(text));
                    }
                    blink = true;
                    deadline = Instant::now() + interval;
                }
                Event::Resize(..) => {
                    screen.reset()?;
                    if !screen::fits(board) {
                        return Ok(None);
                    }
                }
                _ => {}
            }
        }
    }
}
