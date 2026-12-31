use crate::card::Suit;
use std::{env, io::IsTerminal, sync::LazyLock};

enum Palette {
    Plain,
    Basic,
    Indexed,
}

static PALETTE: LazyLock<Palette> = LazyLock::new(|| {
    let term = env::var("TERM").unwrap_or_default();
    if !std::io::stdout().is_terminal()
        || term == "dumb"
        || env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
    {
        Palette::Plain
    } else if term.contains("256color")
        || matches!(env::var("COLORTERM").as_deref(), Ok("truecolor" | "24bit"))
    {
        Palette::Indexed
    } else {
        Palette::Basic
    }
});

#[derive(Clone, Copy)]
pub enum Ink {
    Red,
    Green,
    Slate,
    Violet,
    Cyan,
    Blue,
    Gold,
    Muted,
    Selected,
    Target,
    Active,
}

impl Ink {
    pub fn suit(suit: Suit) -> Self {
        match suit {
            Suit::Red => Self::Red,
            Suit::Green => Self::Green,
            Suit::Black => Self::Slate,
        }
    }

    pub fn paint(self, text: &str) -> String {
        use Ink::*;
        if text.is_empty() {
            return String::new();
        }
        let (basic, indexed) = match self {
            Red => ("91", "38;5;203"),
            Green => ("92", "38;5;78"),
            Slate => ("37", "38;5;146"),
            Violet => ("95", "38;5;177"),
            Cyan => ("1;36", "1;38;5;81"),
            Blue => ("94", "38;5;75"),
            Gold => ("93", "38;5;221"),
            Muted => ("90", "38;5;245"),
            Selected => ("1;7;36", "1;30;48;5;81"),
            Target => ("4;32", "4;38;5;78"),
            Active => ("1;7;32", "1;30;48;5;78"),
        };
        let code = match *PALETTE {
            Palette::Basic => basic,
            Palette::Indexed => indexed,
            Palette::Plain => return text.to_owned(),
        };
        format!("\x1b[{code}m{text}\x1b[0m")
    }
}

pub fn locked(suit: Suit) -> String {
    Ink::suit(suit).paint(&format!("[{}+]", suit.symbol()))
}
