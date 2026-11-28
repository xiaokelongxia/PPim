//! Layout helpers shared by the dashboard and its scrollable tab pages.
use std::{cell::Cell, rc::Rc};

use wxdragon::prelude::*;

/// wxMSW wraps at spaces, so a long Chinese sentence can remain one line.
/// Keep its word wrapping, then split any remaining oversized line using the
/// actual font metrics. The sizer can now reserve the complete text height.
pub(super) fn wrap_label(label: StaticText, content: &str, width: i32) {
    let width = width.max(1);
    label.set_label(content);
    label.wrap(width);
    let wrapped = label.get_label();
    let mut result = String::new();
    for (index, line) in wrapped.split('\n').enumerate() {
        if index > 0 {
            result.push('\n');
        }
        let mut current = String::new();
        for ch in line.chars() {
            let previous_len = current.len();
            current.push(ch);
            if previous_len > 0 && label.get_text_extent(&current).width > width {
                result.push_str(&current[..previous_len]);
                result.push('\n');
                current.clear();
                current.push(ch);
            }
        }
        result.push_str(&current);
    }
    if result != wrapped {
        label.set_label(&result);
    }
}

/// A panel's best size is cached by wx. Updating a descendant's label or
/// visibility must invalidate the enclosing cards before the outer layout.
pub(super) fn relayout_ancestors<W: WxWidget>(window: &W) {
    window.invalidate_best_size();
    window.layout();
    let mut parent = window.get_parent();
    while let Some(window) = parent {
        window.invalidate_best_size();
        window.layout();
        parent = window.get_parent();
    }
}

/// Keep a scrollable page's content minimum separate from its viewport minimum.
/// Paragraphs wrap to the visible page, including after a DPI/window change.
pub(super) fn configure_page(page: ScrolledWindow, paragraphs: &[StaticText]) {
    page.set_min_size(Size::new(0, 0));
    page.set_scroll_rate(10, 10);
    let paragraphs: Vec<_> = paragraphs
        .iter()
        .map(|label| (*label, label.get_label().replace('\n', " ")))
        .collect();
    let last_width = Rc::new(Cell::new(-1));
    page.on_size(move |event| {
        let width = (page.get_client_size().width - page.from_dip(Size::new(72, 0)).width)
            .max(page.from_dip(Size::new(160, 0)).width);
        if last_width.replace(width) != width {
            for (label, original) in &paragraphs {
                wrap_label(*label, original, width);
                if let Some(card) = label.get_parent() {
                    card.invalidate_best_size();
                }
            }
            page.layout();
            page.fit_inside();
        }
        event.skip(true);
    });
    page.layout();
    page.fit_inside();
}

pub(super) fn frame_size_for_work_area(preferred: Size, work_area: Option<Size>) -> Size {
    match work_area {
        Some(work) => Size::new(
            preferred.width.min((work.width - 32).max(1)),
            preferred.height.min((work.height - 48).max(1)),
        ),
        None => preferred,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_fits_small_and_scaled_work_areas_without_a_minimum_floor() {
        let preferred = Size::new(1180, 760);
        for (width, height) in [
            (1920, 1040),
            (1280, 680),
            (960, 520),
            (683, 344),
            (640, 400),
        ] {
            let size = frame_size_for_work_area(preferred, Some(Size::new(width, height)));
            assert!(size.width > 0 && size.width <= width - 32);
            assert!(size.height > 0 && size.height <= height - 48);
        }
    }
}
