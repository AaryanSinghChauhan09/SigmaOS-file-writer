//! SigmaOS-file-writer — text buffer CLI over real files.
//!
//! Commands:
//!   stats <file>              words/chars/lines/reading-time via TextStats
//!   cursor <file> <line> <col>  validate cursor position
//!   append <file> "text"      append slice (sets dirty, saved on write)
//!   write <file> "text"       replace content
//!   info <file>               size + stats summary

use sigmaos_file_writer::DocumentBuffer;
use std::process::ExitCode;

fn load(path: &str) -> Result<DocumentBuffer, String> {
    let mut b = DocumentBuffer::new();
    match std::fs::read_to_string(path) {
        Ok(t) => b.set_text(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("{path}: {e}")),
    }
    Ok(b)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: file-writer stats|cursor|append|write|info <file> [args...]");
        return ExitCode::from(2);
    }
    let cmd = args[0].as_str();
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    match cmd {
        "stats" | "info" => {
            let b = match load(&args[1]) {
                Ok(b) => b,
                Err(e) => return fail(e),
            };
            let s = b.stats();
            println!(
                "{}: {} words, {} chars, {} lines, ~{} min read",
                args[1], s.words, s.characters, s.lines, s.reading_time_minutes
            );
            ExitCode::SUCCESS
        }
        "cursor" => {
            let (Some(line), Some(col)) = (
                args.get(2).and_then(|s| s.parse().ok()),
                args.get(3).and_then(|s| s.parse().ok()),
            ) else {
                return ExitCode::from(2);
            };
            let mut b = match load(&args[1]) {
                Ok(b) => b,
                Err(e) => return fail(e),
            };
            match b.move_cursor(line, col) {
                Ok(()) => {
                    println!("cursor ok at ({line},{col})");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e.to_string()),
            }
        }
        "append" | "write" => {
            let Some(text) = args.get(2) else {
                return ExitCode::from(2);
            };
            let mut b = match load(&args[1]) {
                Ok(b) => b,
                Err(e) => return fail(e),
            };
            if cmd == "write" {
                b.set_text(text.clone());
            } else {
                b.append(text);
            }
            if !b.is_dirty() {
                return fail("buffer unexpectedly clean".into());
            }
            match std::fs::write(&args[1], b.text()) {
                Ok(()) => {
                    b.mark_saved();
                    println!(
                        "{} {}",
                        if cmd == "write" { "wrote" } else { "appended" },
                        args[1]
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("{}: {e}", args[1])),
            }
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    }
}
