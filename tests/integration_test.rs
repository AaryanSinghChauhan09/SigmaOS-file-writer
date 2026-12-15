// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-file-writer (AAA pattern).

use sigmaos_file_writer::{DocumentBuffer, ThemeMode, WriterConfig, WriterError};

#[test]
fn default_config_is_mocha_dark_monospace() {
    // Arrange & Act
    let cfg = WriterConfig::new();

    // Assert
    assert_eq!(cfg.font_family, "JetBrains Mono");
    assert_eq!(cfg.font_size_pt, 14);
    assert_eq!(cfg.line_height_pct, 160);
    assert_eq!(cfg.theme, ThemeMode::MochaDark);
    assert!(cfg.spellcheck);
    assert_eq!(cfg.autosave_interval_sec, 30);
}

#[test]
fn font_size_boundaries() {
    // Arrange
    let mut cfg = WriterConfig::new();

    // Act & Assert
    assert!(cfg.set_font_size(8).is_ok());
    assert!(cfg.set_font_size(72).is_ok());
    assert_eq!(cfg.set_font_size(7), Err(WriterError::InvalidFontSize(7)));
    assert_eq!(cfg.set_font_size(73), Err(WriterError::InvalidFontSize(73)));
}

#[test]
fn line_height_boundaries() {
    // Arrange
    let mut cfg = WriterConfig::new();

    // Act & Assert
    assert!(cfg.set_line_height(100).is_ok());
    assert!(cfg.set_line_height(300).is_ok());
    assert_eq!(
        cfg.set_line_height(99),
        Err(WriterError::InvalidLineHeight(99))
    );
    assert_eq!(
        cfg.set_line_height(301),
        Err(WriterError::InvalidLineHeight(301))
    );
}

#[test]
fn reading_time_rounds_up_at_200_wpm() {
    // Arrange
    let mut buf = DocumentBuffer::new();

    // Act: exactly 200 words -> 1 minute; 201 -> 2 minutes
    buf.set_text("word ".repeat(200));
    let exact = buf.stats();
    buf.set_text("word ".repeat(201));
    let over = buf.stats();

    // Assert
    assert_eq!(exact.reading_time_minutes, 1);
    assert_eq!(over.reading_time_minutes, 2);
}

#[test]
fn stats_count_unicode_characters_not_bytes() {
    // Arrange
    let mut buf = DocumentBuffer::new();

    // Act: "héllo" is 5 chars but 6 bytes
    buf.set_text("héllo wörld");

    // Assert
    assert_eq!(buf.stats().characters, 11);
    assert_eq!(buf.stats().words, 2);
}

#[test]
fn cursor_at_line_end_is_valid_but_past_end_is_not() {
    // Arrange
    let mut buf = DocumentBuffer::new();
    buf.set_text("abc\nde");

    // Act & Assert
    assert!(buf.move_cursor(0, 3).is_ok()); // exactly at end of "abc"
    assert!(buf.move_cursor(1, 2).is_ok()); // at end of "de"
    assert!(buf.move_cursor(1, 3).is_err());
}

#[test]
fn empty_buffer_only_accepts_origin_cursor() {
    // Arrange
    let mut buf = DocumentBuffer::new();

    // Act & Assert
    assert!(buf.move_cursor(0, 0).is_ok());
    assert!(buf.move_cursor(0, 1).is_err());
    assert!(buf.move_cursor(1, 0).is_err());
}

#[test]
fn set_text_resets_cursor_and_marks_dirty() {
    // Arrange
    let mut buf = DocumentBuffer::new();
    buf.set_text("line1\nline2");
    buf.move_cursor(1, 3).unwrap();
    buf.mark_saved();

    // Act
    buf.set_text("replacement");

    // Assert
    assert!(buf.is_dirty());
    assert!(buf.move_cursor(1, 0).is_err()); // only one line now
}

#[test]
fn append_preserves_existing_content() {
    // Arrange
    let mut buf = DocumentBuffer::new();
    buf.set_text("start");

    // Act
    buf.append("-end");

    // Assert
    assert_eq!(buf.text(), "start-end");
    assert_eq!(buf.stats().words, 1);
}

#[test]
fn theme_mode_variants_are_distinct() {
    // Arrange & Act & Assert
    assert_ne!(ThemeMode::MochaDark, ThemeMode::LatteLight);
    assert_ne!(ThemeMode::MochaDark, ThemeMode::Monochrome);
}
