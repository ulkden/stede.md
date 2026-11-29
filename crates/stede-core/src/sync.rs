// SPDX-License-Identifier: GPL-3.0-or-later
//! The rendered pane's place, and keeping it in step with the raw pane.
//!
//! The front end lays the render model out (it knows its fonts and cells)
//! and reports each block's height in rows. The rendered pane's position is
//! a block and a row within it. Scroll sync maps between that and the raw
//! pane's line through each block's source range, proportionally inside a
//! block, so a long code block scrolls smoothly in both panes.

/// The rendered pane's layout (as reported) and where it is scrolled to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rendered {
    /// Rows each block takes, for the document `generation` at `width`.
    heights: Vec<usize>,
    /// Whether any layout has been reported (an empty document has none to report).
    laid_out: bool,
    pub generation: u64,
    pub width: usize,
    block: usize,
    row: usize,
    /// Where the pane was last put: a block, and how far into it as a row of
    /// the rows it had then. `block` and `row` come from this for the layout
    /// in force, so a resize keeps the place and going back restores it.
    place: (usize, usize, usize),
}

impl Rendered {
    /// Whether a layout has been reported for this document and width.
    pub fn is_current(&self, generation: u64, width: usize) -> bool {
        self.laid_out && self.generation == generation && self.width == width
    }

    /// A new layout. The place is kept, at the same share of its block; the
    /// caller syncs it after a new document.
    pub fn set_layout(
        &mut self,
        generation: u64,
        width: usize,
        heights: Vec<usize>,
        height: usize,
    ) {
        self.generation = generation;
        self.width = width;
        self.heights = heights;
        self.laid_out = true;
        self.reflow(height);
    }

    /// The pane's size may have changed: finds the place again.
    pub fn reflow(&mut self, height: usize) {
        let (block, row, rows) = self.place;
        self.block = block;
        self.row = row * self.rows_of(block) / rows.max(1);
        // The last page may move it up here; `place` keeps where it was.
        self.clamp(height);
    }

    /// The place a resize goes back to, to put back with
    /// [`Rendered::restore_place`] when a key turns out to move nothing.
    pub fn place(&self) -> (usize, usize, usize) {
        self.place
    }

    pub fn restore_place(&mut self, place: (usize, usize, usize)) {
        self.place = place;
    }

    /// Remembers where the pane is now as its place.
    fn keep(&mut self) {
        self.place = (self.block, self.row, self.rows_of(self.block));
    }

    pub fn position(&self) -> (usize, usize) {
        (self.block, self.row)
    }

    fn rows_of(&self, block: usize) -> usize {
        self.heights.get(block).copied().unwrap_or(1).max(1)
    }

    /// The furthest place that still fills a pane `height` rows tall.
    fn max_position(&self, height: usize) -> (usize, usize) {
        let height = height.max(1);
        let mut below = 0;
        for b in (0..self.heights.len()).rev() {
            let r = self.rows_of(b);
            if below + r >= height {
                return (b, below + r - height);
            }
            below += r;
        }
        (0, 0)
    }

    fn clamp(&mut self, height: usize) {
        if self.heights.is_empty() {
            (self.block, self.row) = (0, 0);
            return;
        }
        let block = self.block.min(self.heights.len() - 1);
        let row = self.row.min(self.rows_of(block) - 1);
        (self.block, self.row) = (block, row).min(self.max_position(height));
    }

    /// Moves to a place, kept between the top and the last full page.
    pub fn set_position(&mut self, block: usize, row: usize, height: usize) {
        (self.block, self.row) = (block, row);
        self.clamp(height);
        self.keep();
    }

    /// Shows row `row` of `block`. A block that fits the pane shows whole,
    /// so nothing in it is missed; of a taller one, just the row has to.
    /// Moves only if what's wanted is off screen, putting it at the top.
    pub fn reveal(&mut self, block: usize, row: usize, height: usize) {
        if block >= self.heights.len() {
            return;
        }
        let rows = self.rows_of(block);
        if rows <= height {
            if !(self.shows(block, 0, height) && self.shows(block, rows - 1, height)) {
                self.set_position(block, 0, height);
            }
        } else {
            let row = row.min(rows - 1);
            if !self.shows(block, row, height) {
                self.set_position(block, row, height);
            }
        }
    }

    /// Whether row `row` of `block` is on screen.
    fn shows(&self, block: usize, row: usize, height: usize) -> bool {
        if (block, row) < (self.block, self.row) {
            return false;
        }
        // Rows from the top of the view down to it, counted no further than
        // the pane is tall.
        let (mut at, mut above) = (self.block, 0);
        while at < block && above < height + self.row {
            above += self.rows_of(at);
            at += 1;
        }
        at == block && above + row < self.row + height
    }

    /// Whether it's taller than a pane `height` rows tall.
    pub fn can_scroll(&self, height: usize) -> bool {
        self.max_position(height) != (0, 0)
    }

    /// Whether it shows the last full page.
    pub fn at_end(&self, height: usize) -> bool {
        !self.heights.is_empty() && self.position() == self.max_position(height)
    }

    /// Goes to the end: the last full page.
    pub fn to_end(&mut self, height: usize) {
        (self.block, self.row) = self.max_position(height);
        self.keep();
    }

    /// Scrolls by `delta` rows.
    pub fn scroll_rows(&mut self, delta: isize, height: usize) {
        if self.heights.is_empty() {
            return;
        }
        let (mut block, mut row) = (self.block, self.row);
        let mut left = delta.unsigned_abs();
        while left > 0 {
            if delta >= 0 {
                let here = self.rows_of(block);
                if row + 1 < here {
                    let step = left.min(here - 1 - row);
                    row += step;
                    left -= step;
                } else if block + 1 < self.heights.len() {
                    block += 1;
                    row = 0;
                    left -= 1;
                } else {
                    break;
                }
            } else if row > 0 {
                let step = left.min(row);
                row -= step;
                left -= step;
            } else if block > 0 {
                block -= 1;
                row = self.rows_of(block) - 1;
                left -= 1;
            } else {
                break;
            }
        }
        self.set_position(block, row, height);
    }

    /// Follows the raw pane: shows `block`, `into` of its `total` raw rows
    /// (wrapped rows of its source lines) along, at the same share of its
    /// rendered rows. Measuring in rows, not lines, keeps a block whose lines
    /// differ in length (one long line, one short) in step.
    /// Returns the row of the block it aimed for, which the last page may
    /// stop it short of.
    pub fn follow(&mut self, block: usize, into: usize, total: usize, height: usize) -> usize {
        let row = into * self.rows_of(block) / total.max(1);
        self.set_position(block, row, height);
        row
    }

    /// The share of the top block scrolled past: `(block, row, rows)`, for the
    /// raw pane to follow to the same share of that block's source.
    pub fn share(&self) -> (usize, usize, usize) {
        (self.block, self.row, self.rows_of(self.block))
    }

    /// The block shown at the top, for "jump to this block's source".
    pub fn top_block(&self) -> usize {
        self.block
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrolls_by_rows_and_keeps_the_last_page_full() {
        let mut r = Rendered::default();
        r.set_layout(1, 40, vec![2, 10, 3], 4);
        r.scroll_rows(3, 4);
        assert_eq!(r.position(), (1, 1));
        r.scroll_rows(99, 4);
        assert_eq!(
            r.position(),
            (1, 9),
            "4 rows from the end: block 1's last row"
        );
        r.scroll_rows(-11, 4);
        assert_eq!(r.position(), (0, 0));
        r.to_end(4);
        assert_eq!(r.position(), (1, 9));
    }

    #[test]
    fn follows_by_share_of_rows() {
        let mut r = Rendered::default();
        r.set_layout(1, 40, vec![1, 20, 1], 4);
        // Half of block 1's raw rows: half of its 20 rendered rows.
        r.follow(1, 5, 10, 4);
        assert_eq!(r.position(), (1, 10));
        assert_eq!(r.share(), (1, 10, 20));
        r.follow(0, 0, 1, 4);
        assert_eq!(r.position(), (0, 0));
    }

    #[test]
    fn a_new_width_keeps_the_share_and_going_back_restores_it() {
        let mut r = Rendered::default();
        r.set_layout(1, 40, vec![2, 30, 8], 4);
        r.set_position(1, 17, 4);
        r.set_layout(1, 20, vec![2, 60, 8], 4);
        assert_eq!(r.position(), (1, 34));
        r.set_layout(1, 90, vec![2, 7, 8], 4);
        assert_eq!(r.position(), (1, 3));
        r.set_layout(1, 40, vec![2, 30, 8], 4);
        assert_eq!(r.position(), (1, 17));
    }

    #[test]
    fn reveal_moves_only_to_show_what_is_off_screen() {
        let mut r = Rendered::default();
        r.set_layout(1, 40, vec![3, 3, 20, 3], 5);
        r.set_position(1, 1, 5);
        // Row by row in a block taller than the pane: (1,1) to (2,2) show.
        for row in [0, 1, 2] {
            r.reveal(2, row, 5);
            assert_eq!(r.position(), (1, 1), "row {row} shows already");
        }
        r.reveal(2, 3, 5);
        assert_eq!(r.position(), (2, 3), "just below");
        r.reveal(2, 1, 5);
        assert_eq!(r.position(), (2, 1), "above");
        r.reveal(99, 0, 5);
        assert_eq!(r.position(), (2, 1));
    }

    #[test]
    fn reveal_shows_a_block_that_fits_whole() {
        let mut r = Rendered::default();
        r.set_layout(1, 40, vec![3, 3, 20, 3], 5);
        // Its second row is in view, its first isn't.
        r.set_position(1, 1, 5);
        r.reveal(1, 2, 5);
        assert_eq!(r.position(), (1, 0));
        r.reveal(1, 0, 5);
        assert_eq!(r.position(), (1, 0));
        r.reveal(0, 0, 5);
        assert_eq!(r.position(), (0, 0));
        r.reveal(3, 0, 5);
        assert_eq!(r.position(), (2, 18), "the last page stays full");
    }

    #[test]
    fn an_empty_layout_stays_put() {
        let mut r = Rendered::default();
        r.scroll_rows(5, 4);
        assert_eq!(r.position(), (0, 0));
        assert!(!r.is_current(0, 0));
    }
}
