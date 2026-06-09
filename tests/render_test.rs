use ratatui::layout::Rect;
use wiggly::ui::render::split_layout;

const DEFAULT_FOOTER_HEIGHT: u16 = 2;

#[test]
fn given_rect_when_splitting_layout_then_returns_three_chunks() {
    let area = Rect::new(0, 0, 80, 24);

    let chunks = split_layout(area, DEFAULT_FOOTER_HEIGHT);

    assert_eq!(chunks.len(), 3);
}

#[test]
fn given_rect_when_splitting_layout_then_first_chunk_has_height_3() {
    let area = Rect::new(0, 0, 80, 24);

    let [title_area, _, _] = split_layout(area, DEFAULT_FOOTER_HEIGHT);

    assert_eq!(title_area.height, 3);
}

#[test]
fn given_rect_when_splitting_layout_then_last_chunk_has_height_2() {
    let area = Rect::new(0, 0, 80, 24);

    let [_, _, footer_area] = split_layout(area, DEFAULT_FOOTER_HEIGHT);

    assert_eq!(footer_area.height, 2);
}
