use chess_gui::{BoardSession, BoardSize, Color, DragSource, Piece, PieceKind, Square};
use eframe::egui::{self, Color32, CornerRadius, LayerId, Order, Pos2, Rect, Sense, Stroke, Vec2};

use crate::pieces;

const LIGHT_SQUARE: Color32 = Color32::from_rgb(238, 224, 198);
const DARK_SQUARE: Color32 = Color32::from_rgb(168, 126, 92);
const HOVER_HIGHLIGHT: Color32 = Color32::from_rgba_premultiplied(245, 208, 72, 110);
const BOARD_BORDER: Color32 = Color32::from_rgb(64, 52, 42);
const PALETTE_TILE_BG: Color32 = Color32::from_rgb(212, 196, 170);
const PALETTE_TILE_HOVER: Color32 = Color32::from_rgb(228, 214, 188);
const PALETTE_TILE_SIZE: f32 = 46.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoardLayout {
    size: BoardSize,
    rect: Rect,
    tile_size: f32,
}

impl BoardLayout {
    #[must_use]
    pub fn fit(available: Rect, size: BoardSize) -> Self {
        let cols = f32::from(size.cols());
        let rows = f32::from(size.rows());
        let tile_size = (available.width() / cols)
            .min(available.height() / rows)
            .max(0.0);
        let board_size = Vec2::new(tile_size * cols, tile_size * rows);
        let rect = Rect::from_center_size(available.center(), board_size);
        Self {
            size,
            rect,
            tile_size,
        }
    }

    #[must_use]
    pub const fn rect(&self) -> Rect {
        self.rect
    }

    #[must_use]
    pub const fn tile_size(&self) -> f32 {
        self.tile_size
    }

    #[must_use]
    pub fn square_rect(&self, sq: Square) -> Option<Rect> {
        if !self.size.contains(sq) {
            return None;
        }
        let min = Pos2::new(
            self.rect.min.x + f32::from(sq.col) * self.tile_size,
            self.rect.min.y + f32::from(sq.row) * self.tile_size,
        );
        Some(Rect::from_min_size(min, Vec2::splat(self.tile_size)))
    }

    #[must_use]
    pub fn hit_test(&self, pos: Pos2) -> Option<Square> {
        if self.tile_size <= 0.0
            || pos.x < self.rect.min.x
            || pos.x >= self.rect.max.x
            || pos.y < self.rect.min.y
            || pos.y >= self.rect.max.y
        {
            return None;
        }
        let col_f = ((pos.x - self.rect.min.x) / self.tile_size).floor();
        let row_f = ((pos.y - self.rect.min.y) / self.tile_size).floor();
        if col_f < 0.0
            || row_f < 0.0
            || col_f >= f32::from(self.size.cols())
            || row_f >= f32::from(self.size.rows())
        {
            return None;
        }
        let sq = Square::new(row_f as u8, col_f as u8);
        self.size.contains(sq).then_some(sq)
    }
}

fn draw_dimension_stepper(ui: &mut egui::Ui, value: &mut u8) {
    ui.horizontal(|ui| {
        if ui
            .add_enabled(*value > BoardSize::MIN_DIM, egui::Button::new("-"))
            .clicked()
        {
            *value = value.saturating_sub(1).max(BoardSize::MIN_DIM);
        }
        ui.add(egui::DragValue::new(value).range(BoardSize::MIN_DIM..=BoardSize::MAX_DIM));
        if ui
            .add_enabled(*value < BoardSize::MAX_DIM, egui::Button::new("+"))
            .clicked()
        {
            *value = value.saturating_add(1).min(BoardSize::MAX_DIM);
        }
    });
}

pub struct ChessApp {
    session: BoardSession,
}

impl Default for ChessApp {
    fn default() -> Self {
        Self {
            session: BoardSession::standard(),
        }
    }
}

impl ChessApp {
    fn draw_controls_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Board");
        ui.add_space(6.0);

        let current_size = self.session.board().size();
        let mut rows = current_size.rows();
        let mut cols = current_size.cols();

        egui::Grid::new("board_dimensions")
            .num_columns(2)
            .spacing([8.0, 6.0])
            .show(ui, |ui| {
                ui.label("Rows");
                draw_dimension_stepper(ui, &mut rows);
                ui.end_row();

                ui.label("Cols");
                draw_dimension_stepper(ui, &mut cols);
                ui.end_row();
            });

        if (rows != current_size.rows() || cols != current_size.cols())
            && let Some(next_size) = BoardSize::new(rows, cols)
        {
            self.session.resize(next_size);
        }

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Standard 8×8").clicked() {
                self.session.reset_standard();
            }
            if ui.button("Clear").clicked() {
                self.session.clear();
            }
        });

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);
        ui.heading("Pieces");
        ui.label("Drag onto the board");
        ui.add_space(6.0);

        let press_origin = ui.input(|i| {
            i.pointer
                .primary_pressed()
                .then(|| i.pointer.press_origin().or_else(|| i.pointer.latest_pos()))
                .flatten()
        });

        egui::Grid::new("piece_palette")
            .num_columns(2)
            .spacing([6.0, 6.0])
            .show(ui, |ui| {
                for kind in PieceKind::ALL {
                    for color in [Color::White, Color::Black] {
                        let piece = Piece::new(color, kind);
                        self.draw_palette_tile(ui, piece, press_origin);
                    }
                    ui.end_row();
                }
            });
    }

    fn draw_palette_tile(&mut self, ui: &mut egui::Ui, piece: Piece, press_origin: Option<Pos2>) {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::splat(PALETTE_TILE_SIZE), Sense::drag());

        let bg = if response.hovered() {
            PALETTE_TILE_HOVER
        } else {
            PALETTE_TILE_BG
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(4),
            bg,
            Stroke::new(1.0, BOARD_BORDER),
            egui::StrokeKind::Middle,
        );
        pieces::draw_piece(painter, rect, piece);

        if let Some(pos) = press_origin
            && rect.contains(pos)
        {
            self.session.start_palette_drag(piece);
        }
    }

    fn draw_board_canvas(&mut self, ui: &mut egui::Ui) {
        let available = ui.available_rect_before_wrap().shrink(8.0);
        let board_size = self.session.board().size();
        let layout = BoardLayout::fit(available, board_size);

        let _response = ui.allocate_rect(layout.rect(), Sense::drag());

        let (press_origin, pointer_pos) = ui.input(|i| {
            let press = i
                .pointer
                .primary_pressed()
                .then(|| i.pointer.press_origin().or_else(|| i.pointer.latest_pos()))
                .flatten();
            (press, i.pointer.latest_pos())
        });

        if self.session.drag().is_none()
            && let Some(pos) = press_origin
            && let Some(sq) = layout.hit_test(pos)
        {
            self.session.start_board_drag(sq);
        }

        self.update_active_drag(ui, layout);

        let hidden_source = self.session.drag().and_then(|drag| match drag.source() {
            DragSource::Board(sq) => Some(sq),
            DragSource::Palette => None,
        });

        let hovered_drop = self
            .session
            .drag()
            .and(pointer_pos)
            .and_then(|pos| layout.hit_test(pos));

        let painter = ui.painter();
        let board = self.session.board();
        for row in 0..board_size.rows() {
            for col in 0..board_size.cols() {
                let sq = Square::new(row, col);
                let Some(tile_rect) = layout.square_rect(sq) else {
                    continue;
                };
                let is_light = (usize::from(row) + usize::from(col)).is_multiple_of(2);
                let fill = if is_light { LIGHT_SQUARE } else { DARK_SQUARE };
                painter.rect_filled(tile_rect, CornerRadius::ZERO, fill);

                if hovered_drop == Some(sq) {
                    painter.rect_filled(tile_rect, CornerRadius::ZERO, HOVER_HIGHLIGHT);
                }

                if hidden_source != Some(sq)
                    && let Some(piece) = board.get(sq)
                {
                    pieces::draw_piece(painter, tile_rect, piece);
                }
            }
        }

        painter.rect_stroke(
            layout.rect(),
            CornerRadius::ZERO,
            Stroke::new(2.0, BOARD_BORDER),
            egui::StrokeKind::Outside,
        );
    }

    fn update_active_drag(&mut self, ui: &egui::Ui, layout: BoardLayout) {
        if self.session.drag().is_none() {
            return;
        }

        let ctx = ui.ctx();
        let (escaped, unfocused, released, primary_down, secondary_pressed, pointer_pos) = ctx
            .input(|i| {
                (
                    i.key_pressed(egui::Key::Escape),
                    i.viewport().focused == Some(false),
                    i.pointer.primary_released(),
                    i.pointer.primary_down(),
                    i.pointer.secondary_pressed(),
                    i.pointer.latest_pos(),
                )
            });

        if escaped || unfocused {
            self.session.cancel_drag();
            return;
        }

        if released {
            let target = pointer_pos.and_then(|pos| layout.hit_test(pos));
            self.session.drop_drag(target);
            return;
        }

        if !primary_down {
            self.session.cancel_drag();
            return;
        }

        if secondary_pressed && let Some(sq) = pointer_pos.and_then(|pos| layout.hit_test(pos)) {
            self.session.stamp_drag(sq);
        }

        if let (Some(drag), Some(pos)) = (self.session.drag(), pointer_pos) {
            let overlay = ctx.layer_painter(LayerId::new(
                Order::Tooltip,
                ui.scope_id().with("dragged_piece"),
            ));
            let drag_rect = pieces::piece_drag_rect(pos, layout.tile_size());
            pieces::draw_piece(&overlay, drag_rect, drag.piece());
        }
    }
}

impl eframe::App for ChessApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("controls")
            .resizable(false)
            .show(ui, |ui| {
                self.draw_controls_panel(ui);
            });

        egui::CentralPanel::default().show(ui, |ui| {
            self.draw_board_canvas(ui);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(rows: u8, cols: u8) -> BoardSize {
        BoardSize::new(rows, cols).expect("valid board size")
    }

    #[test]
    fn board_layout_centers_square_tiles_for_rectangular_boards() {
        let avail = Rect::from_min_max(Pos2::new(10.0, 20.0), Pos2::new(410.0, 220.0));
        // 400 x 200 available, 4 rows x 5 cols -> tile = min(400/5=80, 200/4=50) = 50
        let layout = BoardLayout::fit(avail, size(4, 5));
        assert!((layout.tile_size() - 50.0).abs() < 1e-5);
        assert!((layout.rect().width() - 250.0).abs() < 1e-5);
        assert!((layout.rect().height() - 200.0).abs() < 1e-5);
        assert!((layout.rect().center().x - avail.center().x).abs() < 1e-5);
        assert!((layout.rect().center().y - avail.center().y).abs() < 1e-5);
    }

    #[test]
    fn board_layout_hit_test_matches_square_rects_and_rejects_outside() {
        let avail = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(320.0, 320.0));
        let board_size = size(3, 7);
        let layout = BoardLayout::fit(avail, board_size);

        for row in 0..board_size.rows() {
            for col in 0..board_size.cols() {
                let sq = Square::new(row, col);
                let sq_rect = layout.square_rect(sq).expect("in-bounds square rect");
                assert_eq!(layout.hit_test(sq_rect.center()), Some(sq));
            }
        }

        assert_eq!(layout.square_rect(Square::new(3, 0)), None);
        assert_eq!(layout.square_rect(Square::new(0, 7)), None);

        let r = layout.rect();
        assert_eq!(
            layout.hit_test(Pos2::new(r.min.x - 1.0, r.center().y)),
            None
        );
        assert_eq!(
            layout.hit_test(Pos2::new(r.center().x, r.min.y - 1.0)),
            None
        );
        assert_eq!(layout.hit_test(Pos2::new(r.max.x, r.center().y)), None);
        assert_eq!(layout.hit_test(Pos2::new(r.center().x, r.max.y)), None);
    }

    #[test]
    fn board_layout_handles_zero_area_and_extreme_dimensions() {
        let empty = Rect::from_min_size(Pos2::ZERO, Vec2::ZERO);
        let empty_layout = BoardLayout::fit(empty, BoardSize::DEFAULT);
        assert_eq!(empty_layout.tile_size(), 0.0);
        assert_eq!(empty_layout.hit_test(Pos2::ZERO), None);

        let big = Rect::from_min_size(Pos2::ZERO, Vec2::new(640.0, 640.0));
        let max_size = size(BoardSize::MAX_DIM, BoardSize::MAX_DIM);
        let max_layout = BoardLayout::fit(big, max_size);
        let last = Square::new(BoardSize::MAX_DIM - 1, BoardSize::MAX_DIM - 1);
        let last_rect = max_layout.square_rect(last).expect("max corner rect");
        assert_eq!(max_layout.hit_test(last_rect.center()), Some(last));
    }
}
