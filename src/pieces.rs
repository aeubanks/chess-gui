use std::f32::consts::{FRAC_PI_2, PI, TAU};

use chess_gui::{Color, Piece, PieceKind};
use eframe::egui::epaint::{Mesh, PathShape, TextureId, Vertex, WHITE_UV};
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

const POINT_DEDUP_EPS_SQ: f32 = 1e-8;
const TRIANGULATE_EPS: f32 = 1e-6;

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

struct ContourBuilder {
    points: Vec<(f32, f32)>,
}

impl ContourBuilder {
    fn new() -> Self {
        Self { points: Vec::new() }
    }

    fn push_point(&mut self, x: f32, y: f32) {
        if let Some(&(lx, ly)) = self.points.last() {
            let dx = x - lx;
            let dy = y - ly;
            if dx * dx + dy * dy <= POINT_DEDUP_EPS_SQ {
                return;
            }
        }
        self.points.push((x, y));
    }

    fn move_to(&mut self, x: f32, y: f32) {
        self.push_point(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.push_point(x, y);
    }

    fn quad_to(&mut self, ctrl: (f32, f32), end: (f32, f32), steps: usize) {
        let Some(&(x0, y0)) = self.points.last() else {
            self.push_point(end.0, end.1);
            return;
        };
        let n = steps.max(1);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let px = u * u * x0 + 2.0 * u * t * ctrl.0 + t * t * end.0;
            let py = u * u * y0 + 2.0 * u * t * ctrl.1 + t * t * end.1;
            self.push_point(px, py);
        }
    }

    fn cubic_to(&mut self, c1: (f32, f32), c2: (f32, f32), end: (f32, f32), steps: usize) {
        let Some(&(x0, y0)) = self.points.last() else {
            self.push_point(end.0, end.1);
            return;
        };
        let n = steps.max(1);
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let u2 = u * u;
            let t2 = t * t;
            let px = u2 * u * x0 + 3.0 * u2 * t * c1.0 + 3.0 * u * t2 * c2.0 + t2 * t * end.0;
            let py = u2 * u * y0 + 3.0 * u2 * t * c1.1 + 3.0 * u * t2 * c2.1 + t2 * t * end.1;
            self.push_point(px, py);
        }
    }

    fn arc(&mut self, cx: f32, cy: f32, r: f32, start_angle: f32, end_angle: f32, steps: usize) {
        let n = steps.max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let angle = start_angle + (end_angle - start_angle) * t;
            self.push_point(cx + r * angle.cos(), cy + r * angle.sin());
        }
    }

    fn close(mut self) -> Vec<(f32, f32)> {
        while self.points.len() >= 2 {
            let first = self.points[0];
            if let Some(&last) = self.points.last() {
                let dx = last.0 - first.0;
                let dy = last.1 - first.1;
                if dx * dx + dy * dy <= POINT_DEDUP_EPS_SQ {
                    self.points.pop();
                    continue;
                }
            }
            break;
        }
        self.points
    }

    fn close_symmetric_x(mut self) -> Vec<(f32, f32)> {
        let right_len = self.points.len();
        for i in (0..right_len).rev() {
            let (x, y) = self.points[i];
            self.push_point(1.0 - x, y);
        }
        self.close()
    }
}

fn cross_2d(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn signed_area_2(points: &[Pos2]) -> f32 {
    let n = points.len();
    if n < 3 {
        return 0.0;
    }
    let mut sum = 0.0_f32;
    for i in 0..n {
        let curr = points[i];
        let next = points[(i + 1) % n];
        sum += curr.x * next.y - next.x * curr.y;
    }
    sum
}

fn point_in_cw_triangle(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    cross_2d(a, b, p) >= -TRIANGULATE_EPS
        && cross_2d(b, c, p) >= -TRIANGULATE_EPS
        && cross_2d(c, a, p) >= -TRIANGULATE_EPS
}

fn triangulate_polygon(points: &[Pos2]) -> Vec<u32> {
    let n = points.len();
    if n < 3 || n > u32::MAX as usize {
        return Vec::new();
    }

    let area2 = signed_area_2(points);
    if !area2.is_finite() || area2.abs() <= 1e-9 {
        return Vec::new();
    }

    // Normalize working ring to clockwise in screen space (+y down, signed_area_2 > 0).
    let mut ring: Vec<usize> = if area2 > 0.0 {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };

    let mut indices = Vec::with_capacity((n - 2) * 3);

    while ring.len() > 3 {
        let len = ring.len();
        let mut clipped = false;

        for i in 0..len {
            let prev_idx = ring[(i + len - 1) % len];
            let curr_idx = ring[i];
            let next_idx = ring[(i + 1) % len];

            let a = points[prev_idx];
            let b = points[curr_idx];
            let c = points[next_idx];

            if cross_2d(a, b, c) <= TRIANGULATE_EPS {
                continue;
            }

            let mut contains_other = false;
            for &other_idx in &ring {
                if other_idx == prev_idx || other_idx == curr_idx || other_idx == next_idx {
                    continue;
                }
                if point_in_cw_triangle(points[other_idx], a, b, c) {
                    contains_other = true;
                    break;
                }
            }

            if !contains_other {
                indices.push(prev_idx as u32);
                indices.push(curr_idx as u32);
                indices.push(next_idx as u32);
                ring.remove(i);
                clipped = true;
                break;
            }
        }

        if !clipped {
            // Drop a near-collinear vertex if present; otherwise abort safely on degenerate input.
            let mut dropped = false;
            for i in 0..len {
                let prev_idx = ring[(i + len - 1) % len];
                let curr_idx = ring[i];
                let next_idx = ring[(i + 1) % len];
                let area = cross_2d(points[prev_idx], points[curr_idx], points[next_idx]);
                if area.abs() <= TRIANGULATE_EPS {
                    ring.remove(i);
                    dropped = true;
                    break;
                }
            }
            if !dropped {
                break;
            }
        }
    }

    if ring.len() == 3 {
        let a = points[ring[0]];
        let b = points[ring[1]];
        let c = points[ring[2]];
        if cross_2d(a, b, c) > 1e-9 {
            indices.push(ring[0] as u32);
            indices.push(ring[1] as u32);
            indices.push(ring[2] as u32);
        }
    }

    indices
}

struct PieceCanvas {
    shapes: Vec<Shape>,
    rect: Rect,
    palette: PiecePalette,
    stroke_width: f32,
}

impl PieceCanvas {
    fn new(rect: Rect, color: Color) -> Self {
        let stroke_width = (rect.width().min(rect.height()) * 0.036).clamp(1.0, 2.4);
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
        Stroke::new((self.stroke_width * 0.8).max(1.0), self.palette.detail)
    }

    fn silhouette(&mut self, contour: &[(f32, f32)]) {
        let points: Vec<Pos2> = contour.iter().map(|&(x, y)| self.pt(x, y)).collect();
        let indices = triangulate_polygon(&points);
        if indices.len() >= 3 {
            let vertices = points
                .iter()
                .map(|&pos| Vertex {
                    pos,
                    uv: WHITE_UV,
                    color: self.palette.fill,
                })
                .collect();
            self.shapes.push(Shape::mesh(Mesh {
                indices,
                vertices,
                texture_id: TextureId::default(),
            }));
        }
        if points.len() >= 3 {
            self.shapes.push(Shape::Path(PathShape::closed_line(
                points,
                self.outline_stroke(),
            )));
        }
    }

    fn detail_path(&mut self, pts: &[(f32, f32)]) {
        if pts.len() < 2 {
            return;
        }
        let points = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        self.shapes
            .push(Shape::Path(PathShape::line(points, self.detail_stroke())));
    }

    fn detail_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        self.detail_path(&[(x0, y0), (x1, y1)]);
    }

    fn detail_quad(&mut self, start: (f32, f32), ctrl: (f32, f32), end: (f32, f32), steps: usize) {
        let mut b = ContourBuilder::new();
        b.move_to(start.0, start.1);
        b.quad_to(ctrl, end, steps);
        self.detail_path(&b.points);
    }

    fn detail_cubic(
        &mut self,
        start: (f32, f32),
        c1: (f32, f32),
        c2: (f32, f32),
        end: (f32, f32),
        steps: usize,
    ) {
        let mut b = ContourBuilder::new();
        b.move_to(start.0, start.1);
        b.cubic_to(c1, c2, end, steps);
        self.detail_path(&b.points);
    }

    fn detail_circle(&mut self, cx: f32, cy: f32, r: f32) {
        self.shapes.push(Shape::circle_filled(
            self.pt(cx, cy),
            self.unit(r),
            self.palette.detail,
        ));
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
        PieceKind::BishopKnight => draw_bishop_knight(&mut canvas),
        PieceKind::RookKnight => draw_rook_knight(&mut canvas),
    }
    canvas.shapes
}

pub fn draw_piece(painter: &Painter, square_rect: Rect, piece: Piece) {
    painter.extend(piece_shapes(square_rect, piece));
}

fn draw_pawn(c: &mut PieceCanvas) {
    let mut b = ContourBuilder::new();
    // Circular head merging smoothly into collar.
    b.arc(0.50, 0.34, 0.13, -FRAC_PI_2, 1.02, 12);
    // Smooth collar rim.
    b.quad_to((0.635, 0.465), (0.635, 0.492), 5);
    b.quad_to((0.635, 0.515), (0.578, 0.522), 5);
    // Concave tapered stem into flaring base.
    b.cubic_to((0.592, 0.625), (0.655, 0.725), (0.722, 0.792), 8);
    b.quad_to((0.765, 0.825), (0.765, 0.865), 5);
    b.line_to(0.765, 0.90);

    let contour = b.close_symmetric_x();
    c.silhouette(&contour);

    c.detail_line(0.42, 0.515, 0.58, 0.515);
    c.detail_line(0.28, 0.848, 0.72, 0.848);
}

fn draw_rook(c: &mut PieceCanvas) {
    let mut b = ContourBuilder::new();
    // Center battlement right edge, crenel, and right battlement flush with turret wall.
    b.move_to(0.575, 0.16);
    b.line_to(0.575, 0.245);
    b.line_to(0.655, 0.245);
    b.line_to(0.655, 0.16);
    b.line_to(0.76, 0.16);
    b.line_to(0.76, 0.315);
    // Turret bevel into tapered tower.
    b.line_to(0.675, 0.375);
    b.line_to(0.715, 0.755);
    // Flared base and plinth.
    b.line_to(0.785, 0.815);
    b.line_to(0.785, 0.90);

    let contour = b.close_symmetric_x();
    c.silhouette(&contour);

    c.detail_line(0.27, 0.315, 0.73, 0.315);
    c.detail_line(0.35, 0.375, 0.65, 0.375);
    c.detail_line(0.31, 0.755, 0.69, 0.755);
    c.detail_line(0.25, 0.832, 0.75, 0.832);
}

fn draw_knight(c: &mut PieceCanvas) {
    let mut b = ContourBuilder::new();
    // Ear tip -> arched mane & neck -> base -> chest -> jaw -> snout -> brow -> ear tip.
    b.move_to(0.46, 0.13);
    b.quad_to((0.54, 0.17), (0.56, 0.22), 5);
    b.cubic_to((0.74, 0.28), (0.81, 0.52), (0.78, 0.77), 14);
    b.quad_to((0.81, 0.81), (0.80, 0.86), 4);
    b.line_to(0.80, 0.90);
    b.line_to(0.22, 0.90);
    b.line_to(0.22, 0.86);
    b.quad_to((0.22, 0.81), (0.27, 0.77), 4);
    b.cubic_to((0.28, 0.65), (0.36, 0.56), (0.45, 0.48), 10);
    b.quad_to((0.37, 0.51), (0.27, 0.55), 6);
    b.quad_to((0.20, 0.56), (0.18, 0.50), 5);
    b.quad_to((0.17, 0.45), (0.22, 0.40), 5);
    b.cubic_to((0.28, 0.33), (0.33, 0.26), (0.39, 0.21), 8);
    b.quad_to((0.42, 0.16), (0.46, 0.13), 5);

    let contour = b.close();
    c.silhouette(&contour);

    c.detail_circle(0.38, 0.31, 0.025);
    c.detail_circle(0.235, 0.47, 0.016);
    c.detail_cubic((0.55, 0.27), (0.68, 0.40), (0.71, 0.58), (0.68, 0.73), 10);
    c.detail_line(0.26, 0.848, 0.76, 0.848);
}

fn draw_bishop(c: &mut PieceCanvas) {
    let mut b = ContourBuilder::new();
    // Top finial orb.
    b.arc(0.50, 0.155, 0.045, -FRAC_PI_2, 0.96, 8);
    // Ogive / teardrop miter.
    b.cubic_to((0.61, 0.24), (0.69, 0.36), (0.64, 0.50), 10);
    b.quad_to((0.62, 0.535), (0.588, 0.55), 4);
    // Collar ring.
    b.quad_to((0.65, 0.565), (0.65, 0.59), 4);
    b.quad_to((0.65, 0.615), (0.585, 0.62), 4);
    // Concave tapered stem and flared base.
    b.cubic_to((0.60, 0.69), (0.66, 0.75), (0.73, 0.80), 8);
    b.quad_to((0.79, 0.83), (0.79, 0.865), 4);
    b.line_to(0.79, 0.90);

    let contour = b.close_symmetric_x();
    c.silhouette(&contour);

    // Miter cross and collar/base accents.
    c.detail_line(0.50, 0.305, 0.50, 0.435);
    c.detail_line(0.44, 0.365, 0.56, 0.365);
    c.detail_line(0.38, 0.59, 0.62, 0.59);
    c.detail_line(0.25, 0.848, 0.75, 0.848);
}

fn draw_queen(c: &mut PieceCanvas) {
    let mut b = ContourBuilder::new();
    // Center pearl (tip 3 of 5).
    b.arc(0.50, 0.14, 0.04, -FRAC_PI_2, 0.82, 8);
    // Inner valley to mid-right pearl (tip 4 of 5).
    b.quad_to((0.55, 0.30), (0.585, 0.42), 6);
    b.quad_to((0.62, 0.32), (0.647, 0.212), 6);
    b.arc(0.675, 0.185, 0.038, 2.36, TAU + 0.92, 10);
    // Outer valley to far-right pearl (tip 5 of 5).
    b.quad_to((0.69, 0.34), (0.71, 0.45), 6);
    b.quad_to((0.76, 0.35), (0.809, 0.263), 6);
    b.arc(0.84, 0.245, 0.036, 2.62, TAU + 1.05, 10);
    // Outer crown flank down to collar and flared base.
    b.cubic_to((0.83, 0.40), (0.78, 0.52), (0.70, 0.61), 8);
    b.quad_to((0.73, 0.635), (0.70, 0.665), 4);
    b.cubic_to((0.71, 0.72), (0.75, 0.77), (0.79, 0.815), 6);
    b.quad_to((0.81, 0.845), (0.80, 0.875), 4);
    b.line_to(0.80, 0.90);

    let contour = b.close_symmetric_x();
    c.silhouette(&contour);

    c.detail_quad((0.33, 0.605), (0.50, 0.575), (0.67, 0.605), 8);
    c.detail_quad((0.33, 0.668), (0.50, 0.642), (0.67, 0.668), 8);
    c.detail_line(0.25, 0.848, 0.75, 0.848);
}

fn draw_king(c: &mut PieceCanvas) {
    let mut b = ContourBuilder::new();
    // Unified cross finial.
    b.move_to(0.538, 0.07);
    b.line_to(0.538, 0.135);
    b.line_to(0.615, 0.135);
    b.line_to(0.615, 0.195);
    b.line_to(0.538, 0.195);
    b.line_to(0.538, 0.275);
    // Central dome shoulder into sweeping right crown lobe.
    b.quad_to((0.58, 0.28), (0.60, 0.315), 4);
    b.cubic_to((0.66, 0.28), (0.83, 0.32), (0.82, 0.455), 10);
    b.cubic_to((0.81, 0.54), (0.75, 0.59), (0.69, 0.635), 8);
    // Collar and flared base.
    b.quad_to((0.72, 0.66), (0.695, 0.69), 4);
    b.cubic_to((0.71, 0.74), (0.75, 0.785), (0.795, 0.82), 6);
    b.quad_to((0.81, 0.85), (0.80, 0.875), 4);
    b.line_to(0.80, 0.90);

    let contour = b.close_symmetric_x();
    c.silhouette(&contour);

    c.detail_line(0.50, 0.33, 0.50, 0.585);
    c.detail_quad((0.33, 0.625), (0.50, 0.595), (0.67, 0.625), 8);
    c.detail_quad((0.33, 0.688), (0.50, 0.662), (0.67, 0.688), 8);
    c.detail_line(0.25, 0.848, 0.75, 0.848);
}

fn draw_bishop_knight(c: &mut PieceCanvas) {
    let mut b = ContourBuilder::new();
    // Bishop miter finial orb (right half) -> miter -> hatband -> knight mane/neck -> base -> chest -> jaw -> snout -> brow -> hatband -> miter (left half) -> finial orb.
    b.arc(0.49, 0.116, 0.036, -FRAC_PI_2, 0.92, 6);
    b.cubic_to((0.59, 0.18), (0.64, 0.27), (0.595, 0.35), 9);
    b.quad_to((0.625, 0.362), (0.61, 0.382), 4);
    b.cubic_to((0.75, 0.43), (0.81, 0.61), (0.78, 0.785), 12);
    b.quad_to((0.81, 0.82), (0.80, 0.865), 4);
    b.line_to(0.80, 0.90);
    b.line_to(0.22, 0.90);
    b.line_to(0.22, 0.865);
    b.quad_to((0.22, 0.82), (0.27, 0.785), 4);
    b.cubic_to((0.28, 0.68), (0.36, 0.60), (0.45, 0.54), 10);
    b.quad_to((0.36, 0.565), (0.26, 0.60), 6);
    b.quad_to((0.19, 0.605), (0.175, 0.55), 5);
    b.quad_to((0.165, 0.50), (0.215, 0.46), 5);
    b.cubic_to((0.275, 0.41), (0.325, 0.385), (0.365, 0.382), 8);
    b.quad_to((0.35, 0.362), (0.385, 0.35), 4);
    b.cubic_to((0.34, 0.27), (0.39, 0.18), (0.468, 0.145), 9);
    b.arc(0.49, 0.116, 0.036, PI - 0.92, 3.0 * FRAC_PI_2, 6);

    let contour = b.close();
    c.silhouette(&contour);

    c.detail_line(0.49, 0.20, 0.49, 0.305);
    c.detail_line(0.44, 0.25, 0.54, 0.25);
    c.detail_line(0.39, 0.368, 0.59, 0.368);
    c.detail_circle(0.375, 0.445, 0.023);
    c.detail_circle(0.23, 0.525, 0.015);
    c.detail_cubic((0.57, 0.42), (0.69, 0.52), (0.71, 0.65), (0.68, 0.76), 10);
    c.detail_line(0.26, 0.852, 0.76, 0.852);
}

fn draw_rook_knight(c: &mut PieceCanvas) {
    let mut b = ContourBuilder::new();
    // Three rook battlements -> parapet bevel -> knight mane/neck -> base -> chest -> jaw -> snout -> brow -> parapet bevel.
    b.move_to(0.29, 0.12);
    b.line_to(0.38, 0.12);
    b.line_to(0.38, 0.21);
    b.line_to(0.44, 0.21);
    b.line_to(0.44, 0.12);
    b.line_to(0.54, 0.12);
    b.line_to(0.54, 0.21);
    b.line_to(0.60, 0.21);
    b.line_to(0.60, 0.12);
    b.line_to(0.69, 0.12);
    b.line_to(0.69, 0.285);
    b.line_to(0.62, 0.335);
    b.cubic_to((0.75, 0.39), (0.81, 0.59), (0.78, 0.785), 12);
    b.quad_to((0.81, 0.82), (0.80, 0.865), 4);
    b.line_to(0.80, 0.90);
    b.line_to(0.22, 0.90);
    b.line_to(0.22, 0.865);
    b.quad_to((0.22, 0.82), (0.27, 0.785), 4);
    b.cubic_to((0.28, 0.67), (0.36, 0.59), (0.45, 0.52), 10);
    b.quad_to((0.36, 0.55), (0.26, 0.585), 6);
    b.quad_to((0.19, 0.59), (0.175, 0.535), 5);
    b.quad_to((0.165, 0.485), (0.215, 0.44), 5);
    b.cubic_to((0.275, 0.385), (0.325, 0.35), (0.36, 0.335), 8);
    b.line_to(0.29, 0.285);

    let contour = b.close();
    c.silhouette(&contour);

    c.detail_line(0.32, 0.285, 0.66, 0.285);
    c.detail_circle(0.375, 0.42, 0.024);
    c.detail_circle(0.23, 0.51, 0.016);
    c.detail_cubic((0.57, 0.38), (0.69, 0.49), (0.71, 0.64), (0.68, 0.76), 10);
    c.detail_line(0.26, 0.85, 0.76, 0.85);
}

pub fn piece_drag_rect(center: Pos2, tile_size: f32) -> Rect {
    Rect::from_center_size(center, Vec2::splat(tile_size.max(24.0)))
}

#[cfg(test)]
mod tests {
    use eframe::egui::epaint::{ClippedShape, Primitive, TessellationOptions, Tessellator};

    use super::*;

    #[test]
    fn ear_clipping_triangulates_concave_polygon_preserving_area_and_orientation() {
        // Non-convex arrow / notched pentagon (both CW and CCW input orientations).
        let cw_concave = vec![
            Pos2::new(0.0, 0.0),
            Pos2::new(10.0, 0.0),
            Pos2::new(10.0, 10.0),
            Pos2::new(5.0, 4.0),
            Pos2::new(0.0, 10.0),
        ];
        let mut ccw_concave = cw_concave.clone();
        ccw_concave.reverse();

        for poly in [&cw_concave, &ccw_concave] {
            let expected_area = signed_area_2(poly).abs() * 0.5;
            let indices = triangulate_polygon(poly);
            assert_eq!(indices.len(), (poly.len() - 2) * 3);

            let mut total_area = 0.0_f32;
            for tri in indices.as_chunks::<3>().0 {
                let a = poly[tri[0] as usize];
                let b = poly[tri[1] as usize];
                let c = poly[tri[2] as usize];
                let cross = cross_2d(a, b, c);
                assert!(
                    cross > 0.0,
                    "triangle {tri:?} does not have consistent CW orientation (cross={cross})"
                );
                total_area += cross * 0.5;
            }
            assert!(
                (total_area - expected_area).abs() < 1e-4,
                "triangulated area {total_area} != polygon area {expected_area}"
            );
        }
    }

    #[test]
    fn all_piece_silhouettes_have_valid_meshes_and_clean_contours() {
        let square_rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(80.0));

        for kind in PieceKind::ALL {
            let shapes = piece_shapes(square_rect, Piece::new(Color::White, kind));
            let mut mesh_count = 0usize;
            let mut closed_path_count = 0usize;

            for shape in shapes {
                match shape {
                    Shape::Mesh(mesh) => {
                        mesh_count += 1;
                        assert!(
                            mesh.indices.len() >= 3 && mesh.indices.len() % 3 == 0,
                            "{kind:?} emitted invalid mesh index count {}",
                            mesh.indices.len()
                        );
                        let mut mesh_area = 0.0_f32;
                        for tri in mesh.indices.as_chunks::<3>().0 {
                            let a = mesh.vertices[tri[0] as usize].pos;
                            let b = mesh.vertices[tri[1] as usize].pos;
                            let c = mesh.vertices[tri[2] as usize].pos;
                            let cross = cross_2d(a, b, c);
                            assert!(
                                cross > 0.0,
                                "{kind:?} mesh triangle {tri:?} has non-positive orientation {cross}"
                            );
                            mesh_area += cross * 0.5;
                        }
                        assert!(
                            mesh_area > 10.0,
                            "{kind:?} mesh area too small: {mesh_area}"
                        );
                    }
                    Shape::Path(path) => {
                        let pts = &path.points;
                        assert!(pts.len() >= 2, "{kind:?} emitted degenerate path");
                        let seg_count = if path.closed {
                            closed_path_count += 1;
                            assert!(pts.len() >= 3, "{kind:?} closed path has < 3 points");
                            assert!(
                                signed_area_2(pts).abs() * 0.5 > 10.0,
                                "{kind:?} closed contour has tiny area"
                            );
                            pts.len()
                        } else {
                            pts.len() - 1
                        };

                        for i in 0..seg_count {
                            let curr = pts[i];
                            let next = pts[(i + 1) % pts.len()];
                            assert!(
                                (next - curr).length() > 1e-3,
                                "{kind:?} has zero-length path segment at index {i}"
                            );
                        }

                        if path.closed {
                            for i in 0..pts.len() {
                                let prev = pts[(i + pts.len() - 1) % pts.len()];
                                let curr = pts[i];
                                let next = pts[(i + 1) % pts.len()];
                                let u = prev - curr;
                                let v = next - curr;
                                let cos = (u.dot(v) / (u.length() * v.length())).clamp(-1.0, 1.0);
                                let angle_deg = cos.acos().to_degrees();
                                assert!(
                                    angle_deg >= 15.0,
                                    "{kind:?} contour vertex {i} has acute miter spike {angle_deg:.2}°"
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }

            assert_eq!(
                mesh_count, 1,
                "{kind:?} should emit a single unified fill mesh"
            );
            assert_eq!(
                closed_path_count, 1,
                "{kind:?} should emit a single closed outer contour"
            );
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
