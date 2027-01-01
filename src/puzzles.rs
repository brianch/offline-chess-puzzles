use iced::widget::{Container, column as col, row, Scrollable, Text, TextInput, Button};
use iced::window::Id;
use iced::{alignment, Alignment, Element, Length, Task, Theme};
use chess::{ChessMove, Color, Piece, Square};
use iced_aw::TabLabel;
use rfd::AsyncFileDialog;
use std::str::FromStr;

use crate::styles::btn_style_simple;
use crate::{Message, Tab, config, lang};

#[derive(Debug, Clone)]
pub enum PuzzleMessage {
    ChangeTextInputs(String),
    CopyText(String),
    OpenLink(String),
    TakeScreenshot,
    ExportToPDF,
    ExportToPGN
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum GameStatus {
    Playing, PuzzleEnded, NoPuzzles,
}

#[derive(Debug, Clone)]
pub struct PuzzleTab {
    pub window_id: Option<Id>,
    pub puzzles: Vec<config::Puzzle>,
    pub current_puzzle: usize,
    pub current_puzzle_move: usize,
    pub current_puzzle_side: Color,
    pub game_status: GameStatus,
    pub current_puzzle_fen: String,
    pub lang: lang::Language,
}

impl PuzzleTab {
    pub fn new() -> Self {
        PuzzleTab {
            window_id: None,
            puzzles: Vec::new(),
            current_puzzle: 0,
            current_puzzle_move: 1,
            current_puzzle_side: Color::White,
            game_status: GameStatus::NoPuzzles,
            current_puzzle_fen: String::new(),
            lang: config::SETTINGS.lang,
        }
    }

    pub fn update(&mut self, message: PuzzleMessage) -> Task<Message> {
        match message {
            PuzzleMessage::ChangeTextInputs(_) => {
                Task::none()
            } PuzzleMessage::CopyText(text) => {
                iced::clipboard::write::<Message>(text)
            } PuzzleMessage::OpenLink(link) => {
                let _ = open::that_detached(link);
                Task::none()
            } PuzzleMessage::TakeScreenshot => {
                iced::window::screenshot(self.window_id.unwrap()).map(Message::ScreenshotCreated)
            } PuzzleMessage::ExportToPDF => {
                Task::perform(PuzzleTab::export("pdf"), Message::ExportPDF)
            } PuzzleMessage::ExportToPGN => {
                Task::perform(PuzzleTab::export("pgn"), Message::ExportPGN)
            }
        }
    }

    pub async fn export(format: &str) -> Option<String> {
        let file_path = AsyncFileDialog::new().add_filter(format,&[format]).set_file_name(String::from("puzzles.") + format).save_file().await;
        file_path.map(|file_path| file_path.path().display().to_string())
    }

    /// Convert move notation to a [ChessMove].
    ///
    /// Notation should be formatted as in the "Moves" column of the Lichess
    /// puzzle CSV. It has four characters denoting the source and target
    /// squares (e.g. "c7c8") and an optional fifth character indicating the
    /// promotion piece (e.g. "n" to promote to a knight).
    pub fn notation_to_move(notation: &str) -> ChessMove {
        let promotion = if notation.len() > 4 {
            match &notation[4..5] {
                "r" => Some(Piece::Rook),
                "n" => Some(Piece::Knight),
                "b" => Some(Piece::Bishop),
                _ => Some(Piece::Queen),
            }
        } else {
            None
        };

        ChessMove::new(
            Square::from_str(&String::from(&notation[..2])).unwrap(),
            Square::from_str(&String::from(&notation[2..4])).unwrap(),
            promotion,
        )
    }
}

impl Tab for PuzzleTab {
    type Message = Message;

    fn title(&self) -> String {
        lang::tr(&self.lang, "current_puzzle")
    }

    fn tab_label(&self) -> TabLabel {
        TabLabel::Text(self.title())
    }

    fn content(&self) -> Element<'_, Message> {
        let col_puzzle_info = if !self.puzzles.is_empty() && self.current_puzzle < self.puzzles.len() {
            Scrollable::new(col![
                Text::new(lang::tr(&self.lang, "puzzle_link")),
                row![
                    TextInput::new("",
                        &("https://lichess.org/training/".to_owned() + &self.puzzles[self.current_puzzle].puzzle_id),
                    ).on_input(PuzzleMessage::ChangeTextInputs),
                    Button::new(Text::new(lang::tr(&self.lang, "copy"))).on_press(PuzzleMessage::CopyText("https://lichess.org/training/".to_owned() + &self.puzzles[self.current_puzzle].puzzle_id)).style(btn_style_simple),
                    Button::new(Text::new(lang::tr(&self.lang, "open"))).on_press(PuzzleMessage::OpenLink("https://lichess.org/training/".to_owned() + &self.puzzles[self.current_puzzle].puzzle_id)).style(btn_style_simple),

                ],
                Text::new(lang::tr(&self.lang, "fen")),
                row![
                    TextInput::new(
                        &self.current_puzzle_fen,
                        &self.current_puzzle_fen,
                    ).on_input(PuzzleMessage::ChangeTextInputs),
                    Button::new(Text::new(lang::tr(&self.lang, "copy"))).on_press(PuzzleMessage::CopyText(self.current_puzzle_fen.clone())).style(btn_style_simple),
                ],
                Text::new(lang::tr(&self.lang, "rating") + &self.puzzles[self.current_puzzle].rating.to_string()),
                Text::new(lang::tr(&self.lang, "rd") + &self.puzzles[self.current_puzzle].rating_deviation.to_string()),
                Text::new(lang::tr(&self.lang, "popularity") + &self.puzzles[self.current_puzzle].popularity.to_string()),
                Text::new(lang::tr(&self.lang, "times_played") + &self.puzzles[self.current_puzzle].nb_plays.to_string()),
                Text::new(lang::tr(&self.lang, "themes")),
                Text::new(&self.puzzles[self.current_puzzle].themes),
                Text::new(lang::tr(&self.lang, "url")),
                row![
                    TextInput::new(
                        &self.puzzles[self.current_puzzle].game_url,
                        &self.puzzles[self.current_puzzle].game_url,
                    ).on_input(PuzzleMessage::ChangeTextInputs),
                    Button::new(Text::new(lang::tr(&self.lang, "copy"))).on_press(PuzzleMessage::CopyText(self.puzzles[self.current_puzzle].game_url.clone())).style(btn_style_simple),
                    Button::new(Text::new(lang::tr(&self.lang, "open"))).on_press(PuzzleMessage::OpenLink(self.puzzles[self.current_puzzle].game_url.clone())).style(btn_style_simple),
                ],
                Button::new(Text::new(lang::tr(&self.lang, "screenshot"))).on_press(PuzzleMessage::TakeScreenshot).style(btn_style_simple),
                Button::new(Text::new(lang::tr(&self.lang, "export_pdf_btn"))).on_press(PuzzleMessage::ExportToPDF).style(btn_style_simple),
                Button::new(Text::new(lang::tr(&self.lang, "export_pgn"))).padding(5).on_press(PuzzleMessage::ExportToPGN).style(btn_style_simple),
            ].padding([0, 30]).spacing(10).align_x(Alignment::Center))
        } else {
            Scrollable::new(col![
                    Text::new(lang::tr(&self.lang, "no_puzzle"))
                    .align_x(alignment::Horizontal::Center)
                    .width(Length::Fill)
                ].spacing(10))
        };
        let content: Element<PuzzleMessage, Theme, iced::Renderer> = Container::new(col_puzzle_info)
            .align_x(alignment::Horizontal::Center).height(Length::Fill).into();

        content.map(Message::PuzzleInfo)
    }
}
