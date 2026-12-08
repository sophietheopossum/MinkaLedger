//! Proustite (the `proustite` crate, generated from Proustite.qml), as
//! `services/Theme.qml` is a facade over the QML singleton, with the
//! ledger's own tokens and the text style its panels are headed with.
//!
//! Every colour the window draws is one of Proustite's, by its token. The
//! md3e controls colour what is chosen, on or active as every Minka app
//! does, from Proustite's scheme: `red` with `ground` on it (Sophie's pick,
//! 28/11/2026), where the QML marked its one primary button with `purpleDim`
//! (modules/PushButton.qml:19).

use anti_webui::prelude::*;
pub use proustite::*;

/// How everything the window builds draws: the md3e components in their
/// compact sizes, and both widget sets in Proustite. The density and the
/// colours belong to the thread, so this is called first in the window's
/// root, in the root `--shot` renders and in the view of every test.
///
/// It also registers the Roboto Flex that comes with md3e, which the first
/// md3e control would register otherwise, so the header's text, drawn
/// before any control is built, is in that font from the first frame
/// wherever the window runs.
pub fn install() {
    proustite::install_compact();
    anti_webui_md3e::ensure_ready();
}

/// The line colours of the balance chart when it draws several accounts at
/// once, in the order they are handed out (`seriesPalette`,
/// services/Theme.qml:27-30). Tokens only, so the chart stays inside the
/// palette; six is as many lines as the chart keeps legible.
pub const SERIES_PALETTE: [u32; 6] = [OK_GREEN, PURPLE, WARN_AMBER, TEXT, RED_DIM, TEXT_MUTED];

/// What a panel is headed with: Roboto Flex, `fontSize - 2` (11 px),
/// `textMuted` (#a3959b), as each QML panel's first line is
/// (modules/EntryForm.qml:334-339).
pub fn section_label(source: impl IntoTextSource) -> Text {
    ui_text(source, FONT_SIZE - 2.0, TEXT_MUTED)
}

/// A line of small print in monospace, `fontSize - 1` (12 px), as the
/// header's error line and its "core up" are (shell.qml:432-437,
/// :518-523).
pub fn small_mono(source: impl IntoTextSource, hex: u32) -> Text {
    mono_text(source, FONT_SIZE - 1.0, hex)
}

/// How high md3e's compact text field is, and how wide an md3e text field
/// is unless it is told (anti-webui-md3e's text_field.rs).
pub const FIELD_H: f32 = 36.0;
pub const FIELD_W: f32 = 280.0;

/// How thick a chosen row's `red` edge is, all round.
pub const CHOSEN_EDGE: f32 = 1.0;

/// A row that is chosen, as a chosen account's in ACCOUNTS and the chosen
/// scenario's are: filled `surfaceRaised`, with a `red` edge, for red
/// marks what is chosen (Sophie's pick, 28/11/2026).
pub fn chosen_row(s: Style) -> Style {
    s.bg(color(SURFACE_RAISED))
        .border(CHOSEN_EDGE)
        .border_color(color(RED))
}

/// A form's box on a part of the window: md3e's outlined card, its outline
/// `line`, filled `surfaceRaised` as the QML's were (shell.qml:581-585,
/// modules/OccurrenceEditor.qml:46).
pub fn raised_card() -> Div {
    anti_webui_md3e::components::outlined_card().dyn_style(|s| s.bg(color(SURFACE_RAISED)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chart_lines_are_the_qmls_six_tokens_in_its_order() {
        // By the tokens' names, as services/Theme.qml:27-30 lists them: what
        // colour each is belongs to Proustite, and a change there is not a
        // change here.
        assert_eq!(
            SERIES_PALETTE,
            [
                proustite::OK_GREEN,
                proustite::PURPLE,
                proustite::WARN_AMBER,
                proustite::TEXT,
                proustite::RED_DIM,
                proustite::TEXT_MUTED,
            ]
        );
    }
}
