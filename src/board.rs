#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    White,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    BishopKnight,
    RookKnight,
    Queen,
    King,
}

impl PieceKind {
    pub const ALL: [Self; 8] = [
        Self::Pawn,
        Self::Knight,
        Self::Bishop,
        Self::Rook,
        Self::BishopKnight,
        Self::RookKnight,
        Self::Queen,
        Self::King,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    pub color: Color,
    pub kind: PieceKind,
}

impl Piece {
    #[must_use]
    pub const fn new(color: Color, kind: PieceKind) -> Self {
        Self { color, kind }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Square {
    pub row: u8,
    pub col: u8,
}

impl Square {
    #[must_use]
    pub const fn new(row: u8, col: u8) -> Self {
        Self { row, col }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoardSize {
    rows: u8,
    cols: u8,
}

impl BoardSize {
    pub const MIN_DIM: u8 = 1;
    pub const MAX_DIM: u8 = 16;
    pub const DEFAULT: Self = Self { rows: 8, cols: 8 };

    #[must_use]
    pub const fn new(rows: u8, cols: u8) -> Option<Self> {
        if rows >= Self::MIN_DIM
            && rows <= Self::MAX_DIM
            && cols >= Self::MIN_DIM
            && cols <= Self::MAX_DIM
        {
            Some(Self { rows, cols })
        } else {
            None
        }
    }

    #[must_use]
    pub const fn rows(self) -> u8 {
        self.rows
    }

    #[must_use]
    pub const fn cols(self) -> u8 {
        self.cols
    }

    #[must_use]
    pub const fn contains(self, sq: Square) -> bool {
        sq.row < self.rows && sq.col < self.cols
    }

    #[must_use]
    const fn cell_count(self) -> usize {
        (self.rows as usize) * (self.cols as usize)
    }

    #[must_use]
    const fn index(self, sq: Square) -> Option<usize> {
        if self.contains(sq) {
            Some((sq.row as usize) * (self.cols as usize) + (sq.col as usize))
        } else {
            None
        }
    }
}

impl Default for BoardSize {
    fn default() -> Self {
        Self::DEFAULT
    }
}

const BACK_RANK: [PieceKind; 8] = [
    PieceKind::Rook,
    PieceKind::Knight,
    PieceKind::Bishop,
    PieceKind::Queen,
    PieceKind::King,
    PieceKind::Bishop,
    PieceKind::Knight,
    PieceKind::Rook,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    size: BoardSize,
    cells: Vec<Option<Piece>>,
}

impl Board {
    #[must_use]
    pub fn empty(size: BoardSize) -> Self {
        Self {
            size,
            cells: vec![None; size.cell_count()],
        }
    }

    #[must_use]
    pub fn standard() -> Self {
        let mut board = Self::empty(BoardSize::DEFAULT);
        for (col_idx, &kind) in BACK_RANK.iter().enumerate() {
            let col = col_idx as u8;
            board.set(Square::new(0, col), Some(Piece::new(Color::Black, kind)));
            board.set(
                Square::new(1, col),
                Some(Piece::new(Color::Black, PieceKind::Pawn)),
            );
            board.set(
                Square::new(6, col),
                Some(Piece::new(Color::White, PieceKind::Pawn)),
            );
            board.set(Square::new(7, col), Some(Piece::new(Color::White, kind)));
        }
        board
    }

    #[must_use]
    pub const fn size(&self) -> BoardSize {
        self.size
    }

    #[must_use]
    pub fn get(&self, sq: Square) -> Option<Piece> {
        let idx = self.size.index(sq)?;
        self.cells.get(idx).copied().flatten()
    }

    pub fn set(&mut self, sq: Square, piece: Option<Piece>) -> bool {
        let Some(idx) = self.size.index(sq) else {
            return false;
        };
        if let Some(cell) = self.cells.get_mut(idx) {
            *cell = piece;
            true
        } else {
            false
        }
    }

    pub fn move_piece(&mut self, from: Square, to: Square) -> bool {
        let Some(from_idx) = self.size.index(from) else {
            return false;
        };
        let Some(to_idx) = self.size.index(to) else {
            return false;
        };
        if from == to {
            return false;
        }
        let Some(piece) = self.cells.get(from_idx).copied().flatten() else {
            return false;
        };
        if let Some(cell) = self.cells.get_mut(from_idx) {
            *cell = None;
        }
        if let Some(cell) = self.cells.get_mut(to_idx) {
            *cell = Some(piece);
        }
        true
    }

    pub fn clear(&mut self) {
        self.cells.fill(None);
    }

    pub fn resize(&mut self, new_size: BoardSize) {
        if new_size == self.size {
            return;
        }
        let mut next = Self::empty(new_size);
        let kept_rows = self.size.rows().min(new_size.rows());
        let kept_cols = self.size.cols().min(new_size.cols());
        for row in 0..kept_rows {
            for col in 0..kept_cols {
                let sq = Square::new(row, col);
                next.set(sq, self.get(sq));
            }
        }
        *self = next;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DragSource {
    Board(Square),
    Palette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DragState {
    piece: Piece,
    source: DragSource,
}

impl DragState {
    #[must_use]
    pub const fn piece(&self) -> Piece {
        self.piece
    }

    #[must_use]
    pub const fn source(&self) -> DragSource {
        self.source
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoardSession {
    board: Board,
    drag: Option<DragState>,
}

impl BoardSession {
    #[must_use]
    pub const fn new(board: Board) -> Self {
        Self { board, drag: None }
    }

    #[must_use]
    pub fn standard() -> Self {
        Self::new(Board::standard())
    }

    #[must_use]
    pub const fn board(&self) -> &Board {
        &self.board
    }

    #[must_use]
    pub const fn drag(&self) -> Option<DragState> {
        self.drag
    }

    pub fn start_board_drag(&mut self, from: Square) -> bool {
        let Some(piece) = self.board.get(from) else {
            return false;
        };
        self.drag = Some(DragState {
            piece,
            source: DragSource::Board(from),
        });
        true
    }

    pub fn start_palette_drag(&mut self, piece: Piece) {
        self.drag = Some(DragState {
            piece,
            source: DragSource::Palette,
        });
    }

    pub fn stamp_drag(&mut self, target: Square) -> bool {
        let Some(drag) = self.drag.as_mut() else {
            return false;
        };
        if !self.board.size().contains(target) {
            return false;
        }
        self.board.set(target, Some(drag.piece));
        match drag.source {
            DragSource::Board(origin) => {
                if origin == target {
                    drag.source = DragSource::Palette;
                }
            }
            DragSource::Palette => {}
        }
        true
    }

    pub fn drop_drag(&mut self, target: Option<Square>) -> bool {
        let Some(drag) = self.drag.take() else {
            return false;
        };
        let in_bounds_target = target.filter(|&sq| self.board.size().contains(sq));
        match drag.source {
            DragSource::Board(from) => match in_bounds_target {
                Some(to) => {
                    self.board.move_piece(from, to);
                }
                None => {
                    self.board.set(from, None);
                }
            },
            DragSource::Palette => {
                if let Some(to) = in_bounds_target {
                    self.board.set(to, Some(drag.piece));
                }
            }
        }
        true
    }

    pub fn cancel_drag(&mut self) {
        self.drag = None;
    }

    pub fn resize(&mut self, new_size: BoardSize) {
        self.drag = None;
        self.board.resize(new_size);
    }

    pub fn clear(&mut self) {
        self.drag = None;
        self.board.clear();
    }

    pub fn reset_standard(&mut self) {
        self.drag = None;
        self.board = Board::standard();
    }
}

impl Default for BoardSession {
    fn default() -> Self {
        Self::standard()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(color: Color, kind: PieceKind) -> Piece {
        Piece::new(color, kind)
    }

    fn size(rows: u8, cols: u8) -> BoardSize {
        BoardSize::new(rows, cols).expect("test board size should be valid")
    }

    #[test]
    fn board_size_enforces_bounds() {
        assert_eq!(BoardSize::new(0, 8), None);
        assert_eq!(BoardSize::new(8, 0), None);
        assert_eq!(BoardSize::new(17, 8), None);
        assert_eq!(BoardSize::new(8, 17), None);

        let min = size(BoardSize::MIN_DIM, BoardSize::MIN_DIM);
        assert_eq!((min.rows(), min.cols()), (1, 1));
        assert!(min.contains(Square::new(0, 0)));
        assert!(!min.contains(Square::new(0, 1)));

        let max = size(BoardSize::MAX_DIM, BoardSize::MAX_DIM);
        assert_eq!((max.rows(), max.cols()), (16, 16));
        assert!(max.contains(Square::new(15, 15)));
        assert!(!max.contains(Square::new(16, 0)));

        assert_eq!(BoardSize::DEFAULT, size(8, 8));
        assert_eq!(
            PieceKind::ALL,
            [
                PieceKind::Pawn,
                PieceKind::Knight,
                PieceKind::Bishop,
                PieceKind::Rook,
                PieceKind::BishopKnight,
                PieceKind::RookKnight,
                PieceKind::Queen,
                PieceKind::King,
            ]
        );
    }

    #[test]
    fn standard_board_matches_initial_chess_setup() {
        let board = Board::standard();
        assert_eq!(board.size(), BoardSize::DEFAULT);

        let back_rank = [
            PieceKind::Rook,
            PieceKind::Knight,
            PieceKind::Bishop,
            PieceKind::Queen,
            PieceKind::King,
            PieceKind::Bishop,
            PieceKind::Knight,
            PieceKind::Rook,
        ];

        for (col, kind) in back_rank.into_iter().enumerate() {
            let col = col as u8;
            assert_eq!(
                board.get(Square::new(0, col)),
                Some(piece(Color::Black, kind))
            );
            assert_eq!(
                board.get(Square::new(1, col)),
                Some(piece(Color::Black, PieceKind::Pawn))
            );
            for row in 2..6 {
                assert_eq!(board.get(Square::new(row, col)), None);
            }
            assert_eq!(
                board.get(Square::new(6, col)),
                Some(piece(Color::White, PieceKind::Pawn))
            );
            assert_eq!(
                board.get(Square::new(7, col)),
                Some(piece(Color::White, kind))
            );
        }
    }

    #[test]
    fn freeform_move_overwrites_and_handles_edge_cases() {
        let mut board = Board::empty(size(4, 5));
        let wk = piece(Color::White, PieceKind::King);
        let wp = piece(Color::White, PieceKind::Pawn);
        let a = Square::new(0, 0);
        let b = Square::new(3, 4);
        let oob = Square::new(4, 0);

        assert!(board.set(a, Some(wk)));
        assert!(board.set(b, Some(wp)));
        assert!(!board.set(oob, Some(wp)));

        // Same-square move is a no-op.
        assert!(!board.move_piece(a, a));
        assert_eq!(board.get(a), Some(wk));

        // Moving from empty or out-of-bounds is a no-op.
        assert!(!board.move_piece(Square::new(1, 1), b));
        assert!(!board.move_piece(a, oob));
        assert_eq!(board.get(a), Some(wk));
        assert_eq!(board.get(b), Some(wp));

        // Freeform move overwrites destination regardless of color or rules.
        assert!(board.move_piece(a, b));
        assert_eq!(board.get(a), None);
        assert_eq!(board.get(b), Some(wk));
    }

    #[test]
    fn resize_preserves_in_bounds_and_drops_out_of_bounds() {
        let mut board = Board::empty(size(5, 6));
        let kept = piece(Color::White, PieceKind::Queen);
        let dropped_row = piece(Color::Black, PieceKind::Rook);
        let dropped_col = piece(Color::Black, PieceKind::Bishop);

        board.set(Square::new(1, 2), Some(kept));
        board.set(Square::new(4, 1), Some(dropped_row));
        board.set(Square::new(1, 5), Some(dropped_col));

        board.resize(size(3, 4));
        assert_eq!(board.size(), size(3, 4));
        assert_eq!(board.get(Square::new(1, 2)), Some(kept));
        assert_eq!(board.get(Square::new(4, 1)), None);
        assert_eq!(board.get(Square::new(1, 5)), None);

        board.resize(size(6, 7));
        assert_eq!(board.size(), size(6, 7));
        assert_eq!(board.get(Square::new(1, 2)), Some(kept));
        assert_eq!(board.get(Square::new(4, 1)), None);
        assert_eq!(board.get(Square::new(1, 5)), None);
    }

    #[test]
    fn session_drag_drop_remove_and_cancel_flows() {
        let mut session = BoardSession::new(Board::empty(size(4, 4)));
        let rook = piece(Color::White, PieceKind::Rook);
        let knight = piece(Color::Black, PieceKind::Knight);
        let sq_a = Square::new(0, 0);
        let sq_b = Square::new(2, 3);

        // Starting a board drag on an empty square does nothing.
        assert!(!session.start_board_drag(sq_a));
        assert_eq!(session.drag(), None);

        // Palette drag spawns on drop without mutating board during drag.
        session.start_palette_drag(rook);
        assert_eq!(session.board().get(sq_a), None);
        let active = session.drag().expect("palette drag should be active");
        assert_eq!(active.piece(), rook);
        assert_eq!(active.source(), DragSource::Palette);
        assert!(session.drop_drag(Some(sq_a)));
        assert_eq!(session.drag(), None);
        assert_eq!(session.board().get(sq_a), Some(rook));

        // Board drag leaves board unchanged until drop, then moves piece.
        assert!(session.start_board_drag(sq_a));
        assert_eq!(session.board().get(sq_a), Some(rook));
        assert_eq!(
            session
                .drag()
                .expect("board drag should be active")
                .source(),
            DragSource::Board(sq_a)
        );
        assert!(session.drop_drag(Some(sq_b)));
        assert_eq!(session.board().get(sq_a), None);
        assert_eq!(session.board().get(sq_b), Some(rook));

        // Cancel leaves board untouched.
        assert!(session.start_board_drag(sq_b));
        session.cancel_drag();
        assert_eq!(session.drag(), None);
        assert_eq!(session.board().get(sq_b), Some(rook));

        // Dropping a board piece off-board removes it.
        assert!(session.start_board_drag(sq_b));
        assert!(session.drop_drag(None));
        assert_eq!(session.board().get(sq_b), None);

        // Dropping a palette piece off-board leaves board unchanged.
        session.start_palette_drag(knight);
        assert!(session.drop_drag(None));
        assert_eq!(session.board().get(sq_b), None);
        assert!(!session.drop_drag(Some(sq_b)));
    }

    #[test]
    fn session_board_commands_clear_active_drag() {
        let mut session = BoardSession::standard();
        let origin = Square::new(0, 0);

        assert!(session.start_board_drag(origin));
        session.resize(size(5, 5));
        assert_eq!(session.drag(), None);
        assert_eq!(session.board().size(), size(5, 5));

        assert!(session.start_board_drag(origin));
        session.clear();
        assert_eq!(session.drag(), None);
        assert_eq!(session.board().get(origin), None);

        session.start_palette_drag(piece(Color::White, PieceKind::Queen));
        session.reset_standard();
        assert_eq!(session.drag(), None);
        assert_eq!(session.board().size(), BoardSize::DEFAULT);
        assert_eq!(
            session.board().get(origin),
            Some(piece(Color::Black, PieceKind::Rook))
        );
    }

    #[test]
    fn session_stamp_drag_no_ops_when_inactive_or_out_of_bounds() {
        let mut session = BoardSession::new(Board::empty(size(3, 3)));
        let sq = Square::new(1, 1);
        let oob = Square::new(3, 0);
        let queen = piece(Color::White, PieceKind::Queen);

        assert!(!session.stamp_drag(sq));
        assert_eq!(session.board().get(sq), None);

        session.start_palette_drag(queen);
        assert!(!session.stamp_drag(oob));
        assert_eq!(
            session.drag().expect("drag should remain active").source(),
            DragSource::Palette
        );
        assert_eq!(session.board().get(sq), None);
    }

    #[test]
    fn session_stamp_drag_from_palette_persists_across_drop_and_cancel() {
        let mut board = Board::empty(size(4, 4));
        let pawn = piece(Color::Black, PieceKind::Pawn);
        let knight = piece(Color::White, PieceKind::Knight);
        let sq_a = Square::new(0, 0);
        let sq_b = Square::new(1, 1);
        let sq_c = Square::new(2, 2);
        board.set(sq_a, Some(pawn));
        let mut session = BoardSession::new(board);

        // Stamp overwrites existing piece and keeps drag active; drop places another copy.
        session.start_palette_drag(knight);
        assert!(session.stamp_drag(sq_a));
        assert_eq!(session.board().get(sq_a), Some(knight));
        assert_eq!(
            session.drag().expect("drag should stay active").source(),
            DragSource::Palette
        );
        assert!(session.drop_drag(Some(sq_b)));
        assert_eq!(session.drag(), None);
        assert_eq!(session.board().get(sq_a), Some(knight));
        assert_eq!(session.board().get(sq_b), Some(knight));

        // Stamped copy persists across off-board drop.
        session.start_palette_drag(pawn);
        assert!(session.stamp_drag(sq_c));
        assert!(session.drop_drag(None));
        assert_eq!(session.board().get(sq_c), Some(pawn));

        // Stamped copy persists across cancel.
        session.start_palette_drag(knight);
        assert!(session.stamp_drag(sq_c));
        session.cancel_drag();
        assert_eq!(session.drag(), None);
        assert_eq!(session.board().get(sq_c), Some(knight));
    }

    #[test]
    fn session_stamp_drag_from_board_preserves_origin_semantics_for_non_origin_targets() {
        let mut board = Board::empty(size(4, 4));
        let rook = piece(Color::White, PieceKind::Rook);
        let origin = Square::new(0, 0);
        let stamp_sq = Square::new(0, 2);
        let drop_sq = Square::new(2, 2);
        board.set(origin, Some(rook));
        let mut session = BoardSession::new(board);

        // Stamp non-origin, then drop on another square: origin clears, stamped and dropped stay.
        assert!(session.start_board_drag(origin));
        assert!(session.stamp_drag(stamp_sq));
        assert_eq!(
            session.drag().expect("drag should stay active").source(),
            DragSource::Board(origin)
        );
        assert!(session.drop_drag(Some(drop_sq)));
        assert_eq!(session.board().get(origin), None);
        assert_eq!(session.board().get(stamp_sq), Some(rook));
        assert_eq!(session.board().get(drop_sq), Some(rook));

        // Stamp non-origin, then drop off-board: origin removed, stamped copy stays.
        assert!(session.start_board_drag(drop_sq));
        assert!(session.stamp_drag(origin));
        assert!(session.drop_drag(None));
        assert_eq!(session.board().get(drop_sq), None);
        assert_eq!(session.board().get(origin), Some(rook));

        // Stamp non-origin, then cancel: origin stays and stamped copy stays.
        assert!(session.start_board_drag(origin));
        assert!(session.stamp_drag(drop_sq));
        session.cancel_drag();
        assert_eq!(session.board().get(origin), Some(rook));
        assert_eq!(session.board().get(drop_sq), Some(rook));
    }

    #[test]
    fn session_stamp_drag_onto_origin_detaches_to_palette() {
        let mut board = Board::empty(size(4, 4));
        let bishop = piece(Color::Black, PieceKind::Bishop);
        let origin = Square::new(1, 1);
        let dest = Square::new(3, 3);
        board.set(origin, Some(bishop));
        let mut session = BoardSession::new(board);

        // Stamp onto origin -> source becomes Palette; dropping elsewhere keeps origin.
        assert!(session.start_board_drag(origin));
        assert!(session.stamp_drag(origin));
        assert_eq!(
            session.drag().expect("drag should stay active").source(),
            DragSource::Palette
        );
        assert!(session.drop_drag(Some(dest)));
        assert_eq!(session.board().get(origin), Some(bishop));
        assert_eq!(session.board().get(dest), Some(bishop));

        // Stamp onto origin -> dropping off-board keeps origin.
        assert!(session.start_board_drag(origin));
        assert!(session.stamp_drag(origin));
        assert_eq!(
            session.drag().expect("drag should stay active").source(),
            DragSource::Palette
        );
        assert!(session.drop_drag(None));
        assert_eq!(session.board().get(origin), Some(bishop));

        // Stamp onto origin -> canceling keeps origin.
        assert!(session.start_board_drag(origin));
        assert!(session.stamp_drag(origin));
        session.cancel_drag();
        assert_eq!(session.board().get(origin), Some(bishop));
    }
}
