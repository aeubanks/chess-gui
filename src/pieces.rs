use chess_gui::{Color, Piece, PieceKind};
use eframe::egui::epaint::{CircleShape, RectShape};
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

struct PieceCanvas {
    shapes: Vec<Shape>,
    rect: Rect,
    palette: PiecePalette,
    stroke_width: f32,
}

impl PieceCanvas {
    fn new(rect: Rect, color: Color) -> Self {
        let stroke_width = (rect.width().min(rect.height()) * 0.04).clamp(1.0, 2.5);
        Self {
            shapes: Vec::new(),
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

    fn poly(&mut self, pts: &[(f32, f32)]) {
        let points = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        self.shapes.push(Shape::convex_polygon(
            points,
            self.palette.fill,
            self.outline_stroke(),
        ));
    }

    fn circle(&mut self, cx: f32, cy: f32, r: f32) {
        self.shapes.push(Shape::Circle(CircleShape {
            center: self.pt(cx, cy),
            radius: self.unit(r),
            fill: self.palette.fill,
            stroke: self.outline_stroke(),
        }));
    }

    fn detail_circle(&mut self, cx: f32, cy: f32, r: f32) {
        self.shapes.push(Shape::circle_filled(
            self.pt(cx, cy),
            self.unit(r),
            self.palette.detail,
        ));
    }

    fn rect_part(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rounding: f32) {
        let r = Rect::from_min_max(self.pt(x0, y0), self.pt(x1, y1));
        self.shapes.push(Shape::Rect(RectShape::new(
            r,
            CornerRadius::same(self.unit(rounding).round() as u8),
            self.palette.fill,
            self.outline_stroke(),
            egui::StrokeKind::Middle,
        )));
    }

    fn detail_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.shapes.push(Shape::line_segment(
            [self.pt(x0, y0), self.pt(x1, y1)],
            self.detail_stroke(),
        ));
    }

    fn draw_base(&mut self) {
        self.poly(&[(0.28, 0.78), (0.72, 0.78), (0.78, 0.88), (0.22, 0.88)]);
        self.rect_part(0.18, 0.86, 0.82, 0.92, 0.02);
    }
}

fn piece_shapes(square_rect: Rect, piece: Piece) -> Vec<Shape> {
    let inset = square_rect.width().min(square_rect.height()) * 0.08;
    let rect = square_rect.shrink(inset);
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return Vec::new();
    }

    let mut canvas = PieceCanvas::new(rect, piece.color);
    match piece.kind {
        PieceKind::Pawn => draw_pawn(&mut canvas),
        PieceKind::Rook => draw_rook(&mut canvas),
        PieceKind::Knight => draw_knight(&mut canvas),
        PieceKind::Bishop => draw_bishop(&mut canvas),
        PieceKind::Queen => draw_queen(&mut canvas),
        PieceKind::King => draw_king(&mut canvas),
    }
    canvas.shapes
}

pub fn draw_piece(painter: &Painter, square_rect: Rect, piece: Piece) {
    painter.extend(piece_shapes(square_rect, piece));
}

fn draw_pawn(c: &mut PieceCanvas) {
    c.draw_base();
    c.poly(&[(0.42, 0.48), (0.58, 0.48), (0.68, 0.78), (0.32, 0.78)]);
    c.rect_part(0.36, 0.44, 0.64, 0.50, 0.02);
    c.circle(0.50, 0.32, 0.14);
}

fn draw_rook(c: &mut PieceCanvas) {
    c.draw_base();
    c.poly(&[(0.34, 0.36), (0.66, 0.36), (0.70, 0.78), (0.30, 0.78)]);
    c.rect_part(0.24, 0.28, 0.76, 0.38, 0.02);
    // Three battlements.
    c.rect_part(0.24, 0.14, 0.36, 0.30, 0.01);
    c.rect_part(0.44, 0.14, 0.56, 0.30, 0.01);
    c.rect_part(0.64, 0.14, 0.76, 0.30, 0.01);
    c.detail_line(0.34, 0.40, 0.66, 0.40);
}

fn draw_knight(c: &mut PieceCanvas) {
    c.draw_base();
    // Neck and arched back.
    c.poly(&[
        (0.40, 0.24),
        (0.58, 0.24),
        (0.70, 0.46),
        (0.72, 0.78),
        (0.30, 0.78),
        (0.34, 0.46),
    ]);
    // Ear.
    c.poly(&[(0.44, 0.26), (0.52, 0.12), (0.58, 0.26)]);
    // Snout and jaw.
    c.poly(&[(0.44, 0.24), (0.48, 0.44), (0.25, 0.50), (0.22, 0.40)]);
    // Eye and mane accent.
    c.detail_circle(0.39, 0.34, 0.03);
    c.detail_line(0.58, 0.32, 0.65, 0.68);
}

fn draw_bishop(c: &mut PieceCanvas) {
    c.draw_base();
    c.poly(&[(0.40, 0.56), (0.60, 0.56), (0.68, 0.78), (0.32, 0.78)]);
    c.rect_part(0.34, 0.52, 0.66, 0.58, 0.02);
    // Pointed miter.
    c.poly(&[
        (0.50, 0.18),
        (0.66, 0.38),
        (0.64, 0.53),
        (0.36, 0.53),
        (0.34, 0.38),
    ]);
    c.circle(0.50, 0.14, 0.055);
    // Diagonal miter slash.
    c.detail_line(0.42, 0.44, 0.58, 0.30);
}

fn draw_queen(c: &mut PieceCanvas) {
    c.draw_base();
    c.poly(&[(0.34, 0.54), (0.66, 0.54), (0.70, 0.78), (0.30, 0.78)]);
    // Five-point coronet decomposed into convex wedges.
    c.poly(&[(0.24, 0.28), (0.76, 0.28), (0.66, 0.56), (0.34, 0.56)]);
    c.poly(&[(0.18, 0.24), (0.38, 0.34), (0.34, 0.56)]);
    c.poly(&[(0.82, 0.24), (0.66, 0.56), (0.62, 0.34)]);
    c.poly(&[(0.50, 0.16), (0.58, 0.34), (0.42, 0.34)]);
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

fn draw_king(c: &mut PieceCanvas) {
    c.draw_base();
    c.poly(&[(0.34, 0.56), (0.66, 0.56), (0.70, 0.78), (0.30, 0.78)]);
    // Crown lobes.
    c.circle(0.34, 0.42, 0.12);
    c.circle(0.66, 0.42, 0.12);
    c.poly(&[(0.26, 0.38), (0.74, 0.38), (0.72, 0.58), (0.28, 0.58)]);
    // Cross finial.
    c.rect_part(0.46, 0.10, 0.54, 0.34, 0.01);
    c.rect_part(0.38, 0.16, 0.62, 0.24, 0.01);
    c.detail_line(0.34, 0.60, 0.66, 0.60);
    c.detail_line(0.50, 0.36, 0.50, 0.56);
}

pub fn piece_drag_rect(center: Pos2, tile_size: f32) -> Rect {
    Rect::from_center_size(center, Vec2::splat(tile_size.max(24.0)))
}

#[cfg(test)]
mod tests {
    use eframe::egui::epaint::{ClippedShape, Primitive, TessellationOptions, Tessellator};

    use super::*;

    #[test]
    fn all_piece_polygons_are_closed_cw_convex_without_sharp_corners() {
        let square_rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(80.0));

        for kind in PieceKind::ALL {
            let shapes = piece_shapes(square_rect, Piece::new(Color::White, kind));
            let mut path_count = 0usize;

            for shape in shapes {
                if let Shape::Path(path) = shape {
                    path_count += 1;
                    assert!(path.closed, "{kind:?} emitted an unclosed path");
                    let pts = &path.points;
                    assert!(
                        pts.len() >= 3,
                        "{kind:?} emitted a path with fewer than 3 vertices"
                    );

                    for i in 0..pts.len() {
                        let prev = pts[(i + pts.len() - 1) % pts.len()];
                        let curr = pts[i];
                        let next = pts[(i + 1) % pts.len()];

                        let e1 = curr - prev;
                        let e2 = next - curr;
                        let cross = e1.x * e2.y - e1.y * e2.x;
                        assert!(
                            cross > 1e-3,
                            "{kind:?} vertex {i} is not strictly convex CW (cross={cross})"
                        );

                        let u = prev - curr;
                        let v = next - curr;
                        let cos = (u.dot(v) / (u.length() * v.length())).clamp(-1.0, 1.0);
                        let angle_deg = cos.acos().to_degrees();
                        assert!(
                            angle_deg >= 25.0,
                            "{kind:?} vertex {i} has sharp interior angle {angle_deg:.2}°"
                        );
                    }
                }
            }

            assert!(path_count > 0, "{kind:?} emitted no polygon paths");
        }
    }

    #[test]
    fn all_pieces_tessellate_within_square_bounds() {
        let tile_sizes = [46.0_f32, 64.0, 96.0];
        let colors = [Color::White, Color::Black];

        for tile_size in tile_sizes {
            let square_rect = Rect::from_min_size(Pos2::new(100.0, 200.0), Vec2::splat(tile_size));
            let bounds = square_rect.expand(4.0);

            for color in colors {
                for kind in PieceKind::ALL {
                    let clipped_shapes: Vec<ClippedShape> =
                        piece_shapes(square_rect, Piece::new(color, kind))
                            .into_iter()
                            .map(|shape| ClippedShape::new(Rect::EVERYTHING, shape))
                            .collect();

                    let mut tessellator =
                        Tessellator::new(1.0, TessellationOptions::default(), [1, 1], Vec::new());
                    let primitives = tessellator.tessellate_shapes(clipped_shapes);

                    let mut vertex_count = 0usize;
                    let mut index_count = 0usize;
                    for primitive in primitives {
                        if let Primitive::Mesh(mesh) = primitive.primitive {
                            vertex_count += mesh.vertices.len();
                            index_count += mesh.indices.len();
                            for vertex in &mesh.vertices {
                                assert!(
                                    vertex.pos.x.is_finite() && vertex.pos.y.is_finite(),
                                    "{color:?} {kind:?} at {tile_size}px produced non-finite vertex {:?}",
                                    vertex.pos
                                );
                                assert!(
                                    bounds.contains(vertex.pos),
                                    "{color:?} {kind:?} at {tile_size}px escaped bounds {bounds:?}: {:?}",
                                    vertex.pos
                                );
                            }
                        }
                    }

                    assert!(
                        vertex_count > 0 && index_count > 0,
                        "{color:?} {kind:?} at {tile_size}px tessellated to an empty mesh"
                    );
                }
            }
        }
    }
}
