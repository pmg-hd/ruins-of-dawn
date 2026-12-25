//! Text measuring, wrapping and drawing, with inline control icons: `Press {jump} to climb`.
use super::{
    font::{Face, Fonts},
    icons::{Icon, IconSet},
    paint::{Painter, Rect},
    theme,
};
use crate::types::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub face: Face,
    pub size: f32,
    pub color: Vec4,
    /// Extra space between letters, in em.
    pub tracking: f32,
    /// Opacity of the drop shadow, for text straight over the 3D scene. From 0.8 up it also outlines the text.
    pub shadow: f32,
}
pub const fn display(size: f32) -> Style {
    Style {
        face: Face::Display,
        size,
        color: theme::IVORY,
        tracking: 0.02,
        shadow: 0.0,
    }
}
pub const fn sans(size: f32) -> Style {
    Style {
        face: Face::Sans,
        size,
        color: theme::IVORY,
        tracking: 0.0,
        shadow: 0.0,
    }
}
impl Style {
    pub const fn color(self, color: Vec4) -> Self {
        Self { color, ..self }
    }
    pub const fn tracking(self, tracking: f32) -> Self {
        Self { tracking, ..self }
    }
    pub const fn shadow(self, shadow: f32) -> Self {
        Self { shadow, ..self }
    }
    pub fn line_height(&self) -> f32 {
        self.size * 1.38
    }
    /// Same style, small enough for `text` to fit in `max` on one line.
    pub fn fit(self, fonts: &Fonts, text: &str, max: f32) -> Self {
        let width = fonts.width(&self, text);
        if width <= max {
            self
        } else {
            Self {
                size: self.size * max / width,
                ..self
            }
        }
    }
}

impl Fonts {
    pub fn width(&self, s: &Style, text: &str) -> f32 {
        let mut chars = text.chars().peekable();
        let mut em = 0.0;
        while let Some(c) = chars.next() {
            let next = chars.peek().copied();
            em += self.advance(s.face, c, next) + if next.is_some() { s.tracking } else { 0.0 };
        }
        em * s.size
    }
}

/// Shadows at least this strong also get an outline.
const HALO: f32 = 0.8;

impl Painter<'_> {
    /// One line. `pos.y` is the vertical middle of the capitals, so text lines up with icons and boxes.
    pub fn text(&mut self, pos: Vec2, align: Align, s: &Style, text: &str) {
        let x = match align {
            Align::Left => pos.x,
            Align::Center => pos.x - self.fonts.width(s, text) * 0.5,
            Align::Right => pos.x - self.fonts.width(s, text),
        };
        let baseline = vec2(x, pos.y + self.fonts.cap_height(s.face) * s.size * 0.5);
        if s.shadow > 0.0 {
            let dark = theme::ABYSS.with_w(s.shadow * s.color.w);
            let drop = vec2(0.0, s.size * 0.05 + 0.6);
            self.glyphs(baseline + drop, s, text, dark);
            if s.shadow >= HALO {
                // Four faint copies around the letters read as a soft outline, even over white marble.
                for side in [
                    vec2(-1.0, -0.6),
                    vec2(1.0, -0.6),
                    vec2(-1.0, 1.0),
                    vec2(1.0, 1.0),
                ] {
                    let offset = side * (s.size * 0.035 + 0.7);
                    self.glyphs(baseline + offset, s, text, dark.with_w(dark.w * 0.5));
                }
            }
        }
        self.glyphs(baseline, s, text, s.color);
    }
    fn glyphs(&mut self, baseline: Vec2, s: &Style, text: &str, color: Vec4) {
        let mut x = baseline.x;
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if let Some(g) = self.fonts.glyph(s.face, s.size, c).copied() {
                let min = vec2(x, baseline.y) + g.min * s.size;
                self.sprite(
                    Rect {
                        min,
                        max: min + g.size * s.size,
                    },
                    g.sprite,
                    color,
                );
            }
            x += (self.fonts.advance(s.face, c, chars.peek().copied()) + s.tracking) * s.size;
        }
    }

    /// Draws the first `visible` characters; `top.y` is the top of the block.
    pub fn paragraph(
        &mut self,
        top: Vec2,
        align: Align,
        text: &Paragraph,
        visible: usize,
        icons: &IconSet,
    ) {
        let s = &text.style;
        let mut left = visible;
        for (n, line) in text.lines.iter().enumerate() {
            let x = match align {
                Align::Left => top.x,
                Align::Center => top.x - line.width * 0.5,
                Align::Right => top.x - line.width,
            };
            let y = top.y + s.line_height() * (n as f32 + 0.5);
            for (dx, piece) in &line.pieces {
                if left == 0 {
                    return;
                }
                match piece {
                    Piece::Text(t) => {
                        let end = t.char_indices().nth(left).map_or(t.len(), |(i, _)| i);
                        self.text(vec2(x + dx, y), Align::Left, s, &t[..end]);
                    }
                    Piece::Icon(i) => {
                        icons.draw(self, *i, vec2(x + dx + icon_margin(s), y), icon_height(s))
                    }
                }
                left = left.saturating_sub(piece.chars());
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text(String),
    Icon(Icon),
}
impl Piece {
    fn chars(&self) -> usize {
        match self {
            Piece::Text(t) => t.chars().count(),
            Piece::Icon(_) => 1,
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Line {
    /// Pieces with their distance from the start of the line.
    pub pieces: Vec<(f32, Piece)>,
    pub width: f32,
}
#[derive(Clone, Debug)]
pub struct Paragraph {
    pub lines: Vec<Line>,
    pub style: Style,
}

fn icon_height(s: &Style) -> f32 {
    s.size * 1.28
}
fn icon_margin(s: &Style) -> f32 {
    s.size * 0.12
}

/// Splits `word` at `{name}` tokens; unknown names stay as text.
fn split_icons(word: &str) -> Vec<Piece> {
    let mut pieces = vec![];
    let mut rest = word;
    while let Some(start) = rest.find('{') {
        let Some(len) = rest[start..].find('}') else {
            break;
        };
        let Some(icon) = Icon::from_name(&rest[start + 1..start + len]) else {
            break;
        };
        if start > 0 {
            pieces.push(Piece::Text(rest[..start].into()));
        }
        pieces.push(Piece::Icon(icon));
        rest = &rest[start + len + 1..];
    }
    if !rest.is_empty() {
        pieces.push(Piece::Text(rest.into()));
    }
    pieces
}

impl Paragraph {
    /// Wraps at spaces and explicit line breaks. Words wider than the line are cut.
    pub fn new(fonts: &Fonts, icons: &IconSet, text: &str, style: Style, max: f32) -> Self {
        let mut w = Wrapper {
            fonts,
            icons,
            style,
            max,
            lines: vec![Line::default()],
        };
        for (n, row) in text.split('\n').enumerate() {
            if n > 0 {
                w.lines.push(Line::default());
            }
            // Only plain spaces break lines, so U+00A0 and U+2003 keep words together.
            row.split(' ')
                .filter(|word| !word.is_empty())
                .for_each(|word| w.word(word));
        }
        Self {
            lines: w.lines,
            style,
        }
    }
    /// Like `new`, but with lines of similar length: centred text never ends in a lonely word.
    pub fn balanced(fonts: &Fonts, icons: &IconSet, text: &str, style: Style, max: f32) -> Self {
        let widest = Self::new(fonts, icons, text, style, max);
        let (mut low, mut high) = (max * 0.4, widest.width() + 0.1);
        let mut best = widest;
        for _ in 0..7 {
            let middle = (low + high) * 0.5;
            let p = Self::new(fonts, icons, text, style, middle);
            if p.lines.len() <= best.lines.len() {
                (high, best) = (middle, p);
            } else {
                low = middle;
            }
        }
        best
    }
    pub fn width(&self) -> f32 {
        self.lines.iter().map(|l| l.width).fold(0.0, f32::max)
    }
    pub fn height(&self) -> f32 {
        self.lines.len() as f32 * self.style.line_height()
    }
    /// Characters to reveal; an icon counts as one.
    pub fn chars(&self) -> usize {
        self.lines
            .iter()
            .flat_map(|l| &l.pieces)
            .map(|(_, p)| p.chars())
            .sum()
    }
}

struct Wrapper<'a> {
    fonts: &'a Fonts,
    icons: &'a IconSet<'a>,
    style: Style,
    max: f32,
    lines: Vec<Line>,
}
impl Wrapper<'_> {
    fn piece_width(&self, p: &Piece) -> f32 {
        match p {
            Piece::Text(t) => {
                self.fonts.width(&self.style, t) + self.style.tracking * self.style.size
            }
            Piece::Icon(i) => {
                self.icons.width(self.fonts, *i, icon_height(&self.style))
                    + 2.0 * icon_margin(&self.style)
            }
        }
    }
    fn word(&mut self, word: &str) {
        let pieces = split_icons(word);
        let width: f32 = pieces.iter().map(|p| self.piece_width(p)).sum();
        let space = self.fonts.width(&self.style, " ") + self.style.tracking * self.style.size;
        let used = self.lines.last().map_or(0.0, |l| l.width);
        if used > 0.0 && used + space + width > self.max {
            self.lines.push(Line::default());
        } else if used > 0.0 {
            self.append(Piece::Text(" ".into()));
        }
        pieces.into_iter().for_each(|p| self.append(p));
    }
    fn append(&mut self, piece: Piece) {
        let width = self.piece_width(&piece);
        let used = self.lines.last().map_or(0.0, |l| l.width);
        match piece {
            Piece::Text(t) if used + width > self.max && t.chars().count() > 1 => {
                self.append_cut(&t)
            }
            piece => {
                if let Some(line) = self.lines.last_mut() {
                    line.pieces.push((line.width, piece));
                    line.width += width;
                }
            }
        }
    }
    /// Fills the current line with as many characters as fit and continues below.
    fn append_cut(&mut self, text: &str) {
        for c in text.chars() {
            let width = self.piece_width(&Piece::Text(c.into()));
            if self
                .lines
                .last()
                .is_some_and(|l| l.width > 0.0 && l.width + width > self.max)
            {
                self.lines.push(Line::default());
            }
            self.append(Piece::Text(c.into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{i18n::Lang, input::Action, ui::font::Fonts};

    fn plain(p: &Paragraph) -> Vec<String> {
        let text = |piece: &Piece| match piece {
            Piece::Text(t) => t.clone(),
            Piece::Icon(i) => format!("<{i:?}>"),
        };
        p.lines
            .iter()
            .map(|l| l.pieces.iter().map(|(_, p)| text(p)).collect())
            .collect()
    }
    fn fonts() -> Fonts {
        Fonts::new(720, 4096).0
    }

    #[test]
    fn wrapped_lines_never_exceed_the_limit() {
        let f = fonts();
        let long = "Every word of this sentence, incluso las palabras más larguísimas, stays inside: \
            Donaudampfschifffahrtsgesellschaftskapitän.";
        for max in [60.0, 140.0, 333.0, 900.0] {
            for style in [sans(17.0), sans(24.0), display(30.0).tracking(0.1)] {
                let p = Paragraph::new(&f, &IconSet::test(), long, style, max);
                assert!(p.width() <= max + 0.01, "{} > {max}", p.width());
                let letters =
                    |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
                assert_eq!(
                    letters(&plain(&p).concat()),
                    letters(long),
                    "text got lost at {max}"
                );
            }
        }
    }

    #[test]
    fn balanced_text_keeps_its_line_count_and_evens_the_lines() {
        let f = fonts();
        let text = "But dawn always comes back. Take a breath and try again.";
        let (plain, even) = (
            Paragraph::new(&f, &IconSet::test(), text, sans(21.0), 520.0),
            Paragraph::balanced(&f, &IconSet::test(), text, sans(21.0), 520.0),
        );
        assert_eq!(plain.lines.len(), even.lines.len());
        let shortest = even.lines.iter().map(|l| l.width).fold(f32::MAX, f32::min);
        assert!(
            shortest > even.width() * 0.7,
            "{shortest} of {}",
            even.width()
        );
    }

    #[test]
    fn measured_width_matches_the_drawn_quads() {
        let f = fonts();
        let mut frame = UiFrame::default();
        let mut p = Painter::new(&mut frame, &f, TexId(0), 16.0 / 9.0, 720);
        let s = sans(24.0);
        let text = "HAMBURGO, Ñandú y piñón";
        p.text(vec2(100.0, 50.0), Align::Left, &s, text);
        p.finish();
        let right = frame.verts.iter().map(|v| v.pos[0]).fold(0.0, f32::max);
        assert!((right - 100.0 - f.width(&s, text)).abs() < 3.0);
    }

    #[test]
    fn explicit_breaks_and_icons() {
        let f = fonts();
        let p = Paragraph::new(
            &f,
            &IconSet::test(),
            "Press {jump}, then\n({nope}) {move}",
            sans(20.0),
            900.0,
        );
        let jump = format!("<{:?}>", Icon::Do(Action::Jump));
        assert_eq!(
            plain(&p),
            [format!("Press {jump}, then"), "({nope}) <Move>".to_string()]
        );
        assert_eq!(p.chars(), "Press _, then({nope}) _".chars().count());
    }

    #[test]
    fn fitted_titles_fit() {
        let f = fonts();
        for l in Lang::ALL {
            let title = crate::i18n::t_in(l, "game.title");
            let s = display(80.0).fit(&f, title, 300.0);
            assert!(f.width(&s, title) <= 300.1);
        }
    }
}
