// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Follow`]: whether the message list keeps to the bottom as answers stream.

/// How close to the bottom, in pixels, still counts as at the bottom.
pub const NEAR_BOTTOM: f32 = 64.0;

/// Whether the list follows new content: yes at first and whenever the reader is at the bottom;
/// no once the reader scrolls up, until they come back down.
///
/// Only a move of the reader turns following off: content growing under a still list (an
/// answer streaming faster than the list scrolls) leaves it on.
///
/// ```
/// use sidekicks_ui::conversation::Follow;
///
/// let mut follow = Follow::default();
/// follow.observe(900.0, 1500.0, 600.0); // at the bottom
/// follow.observe(900.0, 2500.0, 600.0); // an answer grew: still following
/// assert!(follow.following());
/// follow.observe(300.0, 2500.0, 600.0); // the reader scrolled up
/// assert!(!follow.following());
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Follow {
    following: bool,
    offset: f32,
}

impl Default for Follow {
    fn default() -> Self {
        Self {
            following: true,
            offset: 0.0,
        }
    }
}

impl Follow {
    /// Takes in where the list stands: its scroll `offset`, the height of its `content` and of
    /// its visible `port`.
    pub fn observe(&mut self, offset: f32, content: f32, port: f32) {
        if content - (offset + port) <= NEAR_BOTTOM {
            self.following = true;
        } else if offset < self.offset {
            self.following = false;
        }
        self.offset = offset;
    }

    /// Whether new content should be scrolled into view.
    #[must_use]
    pub fn following(&self) -> bool {
        self.following
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_shorter_than_its_port_follows() {
        let mut follow = Follow::default();
        follow.observe(0.0, 200.0, 600.0);
        assert!(follow.following());
    }

    #[test]
    fn coming_back_to_the_bottom_follows_again() {
        let mut follow = Follow::default();
        follow.observe(900.0, 1500.0, 600.0);
        follow.observe(100.0, 1500.0, 600.0);
        assert!(!follow.following());
        follow.observe(400.0, 1500.0, 600.0);
        assert!(
            !follow.following(),
            "scrolling down part of the way is not enough"
        );
        follow.observe(880.0, 1500.0, 600.0);
        assert!(follow.following());
    }
}
