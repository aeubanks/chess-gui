use chess_gui::{Color, Piece, PieceKind};
use eframe::egui::{self, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, Vec2};

struct PiecePalette {
    fill: Color32,
    outline: Color32,
    detail: Color32,
}

fn palette_for(color: Color) -> PiecePalette {
    match color {
        Color::White => PiecePalette {
            fill: Color32::from_rgb(248, 245, 236),
            outline: Color32::from_rgb(32, 30, 28),
            detail: Color32::from_rgb(55, 50, 46),
        },
        Color::Black => PiecePalette {
            fill: Color32::from_rgb(44, 44, 50),
            outline: Color32::from_rgb(18, 18, 22),
            detail: Color32::from_rgb(220, 214, 202),
        },
    }
}

struct PieceCanvas<'a> {
    painter: &'a Painter,
    rect: Rect,
    palette: PiecePalette,
    stroke_width: f32,
}

impl<'a> PieceCanvas<'a> {
    fn new(painter: &'a Painter, rect: Rect, color: Color) -> Self {
        let stroke_width = (rect.width().min(rect.height()) * 0.04).clamp(1.0, 2.5);
        Self {
            painter,
            rect,
            palette: palette_for(color),
            stroke_width,
        }
    }

    fn pt(&self, nx: f32, ny: f32) -> Pos2 {
        Pos2::new(
            self.rect.min.x + nx * self.rect.width(),
            self.rect.min.y + ny * self.rect.height(),
        )
    }

    fn unit(&self, scale: f32) -> f32 {
        self.rect.width().min(self.rect.height()) * scale
    }

    fn outline_stroke(&self) -> Stroke {
        Stroke::new(self.stroke_width, self.palette.outline)
    }

    fn detail_stroke(&self) -> Stroke {
        Stroke::new((self.stroke_width * 0.85).max(1.0), self.palette.detail)
    }

    fn poly(&self, pts: &[(f32, f32)]) {
        let points = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        self.painter.add(Shape::convex_polygon(
            points,
            self.palette.fill,
            self.outline_stroke(),
        ));
    }

    fn circle(&self, cx: f32, cy: f32, r: f32) {
        self.painter.circle(
            self.pt(cx, cy),
            self.unit(r),
            self.palette.fill,
            self.outline_stroke(),
        );
    }

    fn rect_part(&self, x0: f32, y0: f32, x1: f32, y1: f32, rounding: f32) {
        let r = Rect::from_min_max(self.pt(x0, y0), self.pt(x1, y1));
        self.painter.rect(
            r,
            CornerRadius::same(self.unit(rounding).round() as u8),
            self.palette.fill,
            self.outline_stroke(),
            egui::StrokeKind::Middle,
        );
    }

    fn detail_line(&self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.painter
            .line_segment([self.pt(x0, y0), self.pt(x1, y1)], self.detail_stroke());
    }

    fn draw_base(&self) {
        self.poly(&[(0.22, 0.88), (0.78, 0.88), (0.72, 0.78), (0.28, 0.78)]);
        self.rect_part(0.18, 0.86, 0.82, 0.92, 0.02);
    }
}

pub fn draw_piece(painter: &Painter, square_rect: Rect, piece: Piece) {
    let inset = square_rect.width().min(square_rect.height()) * 0.08;
    let rect = square_rect.shrink(inset);
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }

    let canvas = PieceCanvas::new(painter, rect, piece.color);
    match piece.kind {
        PieceKind::Pawn => draw_pawn(&canvas),
        PieceKind::Rook => draw_rook(&canvas),
        PieceKind::Knight => draw_knight(&canvas),
        PieceKind::Bishop => draw_bishop(&canvas),
        PieceKind::Queen => draw_queen(&canvas),
        PieceKind::King => draw_king(&canvas),
    }
}

fn draw_pawn(c: &PieceCanvas<'_>) {
    c.draw_base();
    c.poly(&[(0.32, 0.78), (0.68, 0.78), (0.58, 0.48), (0.42, 0.48)]);
    c.rect_part(0.36, 0.44, 0.64, 0.50, 0.02);
    c.circle(0.50, 0.32, 0.14);
}

fn draw_rook(c: &PieceCanvas<'_>) {
    c.draw_base();
    c.poly(&[(0.30, 0.78), (0.70, 0.78), (0.66, 0.36), (0.34, 0.36)]);
    c.rect_part(0.24, 0.28, 0.76, 0.38, 0.02);
    // Three battlements.
    c.rect_part(0.24, 0.14, 0.36, 0.30, 0.01);
    c.rect_part(0.44, 0.14, 0.56, 0.30, 0.01);
    c.rect_part(0.64, 0.14, 0.76, 0.30, 0.01);
    c.detail_line(0.34, 0.40, 0.66, 0.40);
}

fn draw_knight(c: &PieceCanvas<'_>) {
    c.draw_base();
    // Neck and arched back.
    c.poly(&[
        (0.30, 0.78),
        (0.72, 0.78),
        (0.70, 0.46),
        (0.58, 0.24),
        (0.40, 0.24),
        (0.34, 0.46),
    ]);
    // Ear.
    c.poly(&[(0.44, 0.26), (0.52, 0.12), (0.58, 0.26)]);
    // Snout and jaw.
    c.poly(&[(0.44, 0.24), (0.22, 0.40), (0.25, 0.50), (0.48, 0.44)]);
    // Eye and mane accent.
    c.painter
        .circle_filled(c.pt(0.39, 0.34), c.unit(0.03), c.palette.detail);
    c.detail_line(0.58, 0.32, 0.65, 0.68);
}

fn draw_bishop(c: &PieceCanvas<'_>) {
    c.draw_base();
    c.poly(&[(0.32, 0.78), (0.68, 0.78), (0.60, 0.56), (0.40, 0.56)]);
    c.rect_part(0.34, 0.52, 0.66, 0.58, 0.02);
    // Pointed miter.
    c.poly(&[
        (0.36, 0.53),
        (0.64, 0.53),
        (0.66, 0.38),
        (0.50, 0.18),
        (0.34, 0.38),
    ]);
    c.circle(0.50, 0.14, 0.055);
    // Diagonal miter slash.
    c.detail_line(0.42, 0.44, 0.58, 0.30);
}

fn draw_queen(c: &PieceCanvas<'_>) {
    c.draw_base();
    c.poly(&[(0.30, 0.78), (0.70, 0.78), (0.66, 0.54), (0.34, 0.54)]);
    // Five-point coronet decomposed into convex wedges.
    c.poly(&[(0.34, 0.56), (0.66, 0.56), (0.76, 0.28), (0.24, 0.28)]);
    c.poly(&[(0.24, 0.36), (0.34, 0.56), (0.18, 0.24)]);
    c.poly(&[(0.76, 0.36), (0.66, 0.56), (0.82, 0.24)]);
    c.poly(&[(0.42, 0.34), (0.58, 0.34), (0.50, 0.16)]);
    // Crown pearls.
    for &(px, py) in &[
        (0.18, 0.22),
        (0.34, 0.18),
        (0.50, 0.14),
        (0.66, 0.18),
        (0.82, 0.22),
    ] {
        c.circle(px, py, 0.042);
    }
    c.detail_line(0.34, 0.60, 0.66, 0.60);
}

fn draw_king(c: &PieceCanvas<'_>) {
    c.draw_base();
    c.poly(&[(0.30, 0.78), (0.70, 0.78), (0.66, 0.56), (0.34, 0.56)]);
    // Crown lobes.
    c.circle(0.34, 0.42, 0.12);
    c.circle(0.66, 0.42, 0.12);
    c.poly(&[(0.28, 0.58), (0.72, 0.58), (0.74, 0.38), (0.26, 0.38)]);
    // Cross finial.
    c.rect_part(0.46, 0.10, 0.54, 0.34, 0.01);
    c.rect_part(0.38, 0.16, 0.62, 0.24, 0.01);
    c.detail_line(0.34, 0.60, 0.66, 0.60);
    c.detail_line(0.50, 0.36, 0.50, 0.56);
}

pub fn piece_drag_rect(center: Pos2, tile_size: f32) -> Rect {
    Rect::from_center_size(center, Vec2::splat(tile_size.max(24.0)))
}
