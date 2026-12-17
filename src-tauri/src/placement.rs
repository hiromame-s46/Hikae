//! カーソルのある画面の作業領域を原点とする論理座標。OS の座標変換は呼び出し側だけで行う。
use serde::Serialize;

// src/panel/layout.ts と同じ単位。端では影と一覧の余白だけを作業領域の外に出せる。
const MARGIN: f64 = 18.0;
const LIST: f64 = 340.0;
const PREVIEW: f64 = 320.0 + 10.0;
const HEIGHT: f64 = 404.0;
const HEADER: f64 = 82.0;
const EDGE: f64 = 6.0;

#[derive(Debug, Default, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Flow {
    #[default]
    Down,
    /// 上端に検索欄の分の空きがない。検索欄を下に置く。
    HeaderBelow,
    /// 下端では最新の行を一番下に置き、そこから上に向けて開く。
    Up,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    pub side: &'static str,
    pub flow: Flow,
    pub list_height: f64,
    pub list_top: f64,
}

impl Default for Layout {
    fn default() -> Self {
        Self { side: "right", flow: Flow::Down, list_height: HEIGHT, list_top: 0.0 }
    }
}

pub struct Position {
    pub x: f64,
    pub y: f64,
    pub layout: Layout,
}

/// 影を含めた固定サイズのウィンドウを動かす。小さい画面では一覧の高さだけ縮め、
/// 1 行目ではなく別の行にカーソルが乗るようなウィンドウ全体のクランプを避ける。
pub fn place(cx: f64, cy: f64, width: f64, height: f64, image: bool) -> Position {
    let half = if image { 26.0 } else { 16.0 };
    let (cx, cy) = (cx.clamp(0.0, width), cy.clamp(0.0, height));
    // 通常は行の左から 86pt の位置。左右の候補のうち、この位置に近いほうを選ぶ。
    // 狭い画面ではプレビューよりも、行のクリックできる範囲を優先する。
    let ideal = cx - 86.0;
    let left = ideal.clamp(-EDGE, (width - LIST + EDGE).max(-EDGE));
    let right_preview = left.min(width - LIST - PREVIEW).max(cx - LIST + EDGE + 1.0).max(-EDGE);
    let left_preview = left.max(PREVIEW).min(cx - EDGE).min(width - LIST + EDGE);
    let (side, x) = if cx < (PREVIEW + EDGE).min(width / 2.0)
        || (cx < width - PREVIEW - EDGE && (right_preview - ideal).abs() <= (left_preview - ideal).abs()) {
        ("right", right_preview)
    } else {
        ("left", left_preview - PREVIEW)
    };

    let down_top = cy - HEADER - half;
    let bottom = (cy + half + EDGE).min(height + EDGE);
    let (flow, top, h) = if down_top < 0.0 {
        let top = (cy - half - EDGE).max(-EDGE);
        (Flow::HeaderBelow, top, (height - top).min(HEIGHT))
    } else if down_top + HEIGHT <= height || height - down_top >= bottom {
        (Flow::Down, down_top, (height - down_top).min(HEIGHT))
    } else {
        (Flow::Up, (bottom - HEIGHT).max(0.0), bottom.min(HEIGHT))
    };
    let frame_top = top.min((height + EDGE - HEIGHT).max(0.0));
    Position {
        x: x - MARGIN,
        y: frame_top - MARGIN,
        layout: Layout { side, flow, list_height: h, list_top: top - frame_top },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn points_at_first_row_even_on_short_screens_and_with_images() {
        for height in [480., 600., 768., 1050., 1440.] {
            for image in [false, true] {
                let half = if image { 26.0 } else { 16.0 };
                for cy in 0..height as usize {
                    let cy = cy as f64;
                    let p = place(460., cy, 1400., height, image);
                    let top = p.y + MARGIN + p.layout.list_top;
                    let h = p.layout.list_height;
                    let center = top + match p.layout.flow {
                        Flow::Down => HEADER + half,
                        Flow::HeaderBelow => EDGE + half,
                        Flow::Up => h - EDGE - half,
                    };
                    assert_eq!(center, cy.clamp(half, height - half));
                    assert!(cy >= center - half && cy < center + half);
                    assert!(top >= -EDGE && top + h <= height + EDGE);
                    assert!(p.layout.list_top + h <= HEIGHT);
                }
            }
        }
    }

    #[test]
    fn flips_preview_without_losing_the_pointer() {
        for width in [540., 640., 670., 706., 1024., 1440., 2560.] {
            for x in 0..width as usize {
                let x = x as f64;
                let p = place(x, 400., width, 900., false);
                let left = p.x + MARGIN;
                let list = left + if p.layout.side == "left" { PREVIEW } else { 0. };
                if width >= LIST + PREVIEW {
                    assert!(left >= -EDGE && left + LIST + PREVIEW <= width + EDGE);
                }
                assert!(x >= list + EDGE && x < list + LIST - EDGE);
            }
        }
    }
}
