use super::*;
use crate::board::FreeCellState;
use crate::card::{Card::*, Suit::*};

fn board() -> Board {
    let mut b = Board::deal_seeded(42);
    for col in &mut b.columns {
        col.clear()
    }
    b.columns[3] = vec![
        Dragon(Red),
        Numbered(Red, 6),
        Numbered(Green, 5),
        Numbered(Black, 4),
    ];
    b.columns[5] = vec![Numbered(Green, 7)];
    b.free_cells[1] = FreeCellState::Card(Numbered(Red, 1));
    b
}

#[test]
fn short_commands_and_solver_output() {
    use crate::solver::SolverMove::*;
    let b = board();
    for (step, text) in [
        (
            ColToCol {
                src: 3,
                dst: 5,
                depth_from_top: 0,
            },
            "35",
        ),
        (
            ColToCol {
                src: 3,
                dst: 5,
                depth_from_top: 2,
            },
            "3+3 5",
        ),
        (ColToFree { src: 3, dst: 0 }, "3a"),
        (FreeToCol { src: 1, dst: 5 }, "b5"),
        (ColToFound { src: 3 }, "3f"),
        (FreeToFound { src: 2 }, "cf"),
        (Merge { suit: Red }, "dr"),
        (Merge { suit: Green }, "dg"),
        (Merge { suit: Black }, "db"),
    ] {
        assert_eq!(step.to_command_str(), text);
        parse_command(text, &b).unwrap();
    }
    assert_eq!(parse_command("3 5", &b), parse_command("35", &b));
    assert_eq!(parse_command("s", &b), parse_command("solve", &b));
    for old in [
        "cc 3 5", "cc 3:2 5", "cf 3 0", "fc 1 5", "ctf 3", "ftf 2", "dr r", "dragon g",
    ] {
        assert!(parse_command(old, &b).is_err());
        assert!(Choices::new(&b).matching(old).is_empty());
    }
}

#[test]
fn longest_stack_depends_on_target() {
    let mut b = board();
    b.columns[1].push(Numbered(Red, 5));
    b.columns[2].push(Numbered(Black, 6));
    for (dst, count) in [(0, 3), (1, 1), (2, 2), (5, 3)] {
        assert_eq!(
            parse_command(&format!("3*{dst}"), &b).unwrap(),
            parse_command(&format!("3+{count} {dst}"), &b).unwrap()
        );
    }
    assert!(parse_command("3*3", &b).is_err());
    assert!(parse_command("3+0 2", &b).is_err());
    assert!(preview(&b, "3+18446744073709551615 5").error.is_some());
}

#[test]
fn blink_only_on_first_card_and_restore_colors() {
    let mut b = board();
    b.columns[2].push(Numbered(Black, 6));
    for (text, label) in [
        ("3", "B4"),
        ("3+2", "G5"),
        ("3*", "R6"),
        ("3*2", "G5"),
        ("5*", "G7"),
        ("3*5", "R6"),
        ("3+3 5", "R6"),
        ("b", "R1"),
    ] {
        let line = Line {
            text: text.into(),
            ..Default::default()
        };
        let on = screen::layout(&b, 0, &line, true).join("\n");
        let off = screen::layout(&b, 0, &line, false).join("\n");
        assert_eq!(on.matches("\x1b[30;107m").count(), 1);
        assert!(on.contains(&format!("\x1b[30;107m[{label}]\x1b[0m")));
        assert!(!off.contains("107m"));
        assert!(off.contains("FL"));
        assert!(!off.contains('*'));
    }
}

#[test]
fn completions_are_legal_and_side_effect_free() {
    for seed in 0..32 {
        let mut b = Board::deal_seeded(seed);
        b.auto_move();
        let before = b.clone();
        let choices = Choices::new(&b);
        for prefix in ["", "3", "3+", "3*", "a", "b", "c", "d"] {
            for s in choices.matching(prefix) {
                parse_command(&s, &b).unwrap();
                assert_eq!(preview(&b, &s).error, None, "{s}");
            }
        }
        assert_eq!(before, b);
    }
}

#[test]
fn locked_dragons_keep_their_suit_and_show_completion() {
    let mut b = board();
    b.free_cells = crate::card::Suit::ALL.map(FreeCellState::DragonLocked);
    let rows = screen::layout(&b, 0, &Line::default(), false);
    let progress = screen::dragon_status(&b);
    for suit in crate::card::Suit::ALL {
        let ink = style::Ink::suit(suit);
        assert!(rows[2].contains(&ink.paint(&format!("[{}+]", suit.symbol()))));
        assert!(progress.contains(&ink.paint(&format!("{} done", suit.symbol()))));
    }
    assert!(!progress.contains("0/4"));
}

#[test]
fn dragon_completion_needs_a_slot() {
    let mut b = board();
    for col in &mut b.columns[..4] {
        col.push(Dragon(Green))
    }
    assert_eq!(Choices::new(&b).matching("d"), ["dg"]);
    b.free_cells.fill(FreeCellState::DragonLocked(Red));
    assert!(Choices::new(&b).matching("d").is_empty());
}

#[test]
fn navigate_stack_and_cancel() {
    use KeyCode::*;
    let b = board();
    let choices = Choices::new(&b);
    let mut line = Line::default();
    for (key, expected) in [
        (Right, "3"),
        (Up, "3+2 "),
        (Up, "3+3 "),
        (Up, "3+3 "),
        (Char(' '), "3+3 0"),
        (Right, "3+3 1"),
        (BackTab, "3+3 0"),
        (Esc, "3+3 "),
        (Esc, ""),
    ] {
        assert_eq!(line.key(key.into(), &b, &choices, &[]), None);
        assert_eq!(line.text, expected);
    }
}

#[test]
fn typed_stack_takes_priority_over_history() {
    use KeyCode::*;
    let b = board();
    let choices = Choices::new(&b);
    let history = ["35".to_owned()];
    let mut line = Line::default();
    for (key, expected) in [
        (Char('3'), "3"),
        (Char('+'), "3+"),
        (Up, "3+2 "),
        (Up, "3+3 "),
        (Up, "3+3 "),
        (Down, "3+2 "),
        (Down, "3"),
        (Up, "3+2 "),
        (Esc, ""),
        (Up, "35"),
        (Down, ""),
        (Char('5'), "5"),
        (Char('+'), "5+"),
        (Up, "5+"),
    ] {
        assert_eq!(line.key(key.into(), &b, &choices, &history), None);
        assert_eq!(line.text, expected);
    }
    assert!(line.error.is_some());
}

#[test]
fn enter_accepts_only_unique_moves() {
    let mut b = board();
    b.columns[2].push(Dragon(Black));
    for i in [0, 1, 4, 6, 7] {
        b.columns[i].push(Dragon(Red))
    }
    b.free_cells[0] = FreeCellState::DragonLocked(Green);
    let choices = Choices::new(&b);
    let mut line = Line::default();
    for (text, expected) in [
        ("2", Some("2c")),
        ("ne", None),
        ("sol", None),
        ("35", None),
        ("3*5", Some("3*5")),
    ] {
        line.set(text.into());
        assert_eq!(
            line.key(KeyCode::Enter.into(), &b, &choices, &[])
                .as_deref(),
            expected
        );
    }
}
