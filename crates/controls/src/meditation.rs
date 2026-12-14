//! Meditation shows both script axis pairs after its two trigger gauges. Other activities use
//! the same script actions, so their reads alone must never take over the camera.
pub const RIGHT_X: usize = 0x2BB;
pub const RIGHT_Y: usize = 0x2BC;

const LEFT: &str = "INPUTHC_0x1f8eef84,INPUTHC_0x5418d8ab";
const RIGHT: &str = "INPUTHC_0xa6b769e9,INPUTHC_0x27a5ebc0";
/// The two trigger gauges are drawn before the balancing phase starts. Keep looking for the
/// right-axis reads long enough to cover that transition (the old 12-frame arm expired first on
/// slower hosts).
const ARM_FRAMES: u32 = 60;

#[derive(Default)]
pub struct Gauges {
    pair: Option<(usize, u32)>,
}

impl Gauges {
    pub const fn new() -> Self {
        Self { pair: None }
    }

    pub fn observe(&mut self, component: usize, left: Option<&str>, right: Option<&str>, frame: u32) {
        if left == Some(LEFT) && right == Some(RIGHT) {
            self.pair = Some((component, frame));
        } else if self.pair.is_some_and(|(owner, _)| owner == component) {
            self.pair = None;
        }
    }

    /// The HUD can set the pictures just once. Sustain that cue only while the game keeps
    /// reading both right axes. Never re-arm from unrelated reads after the activity ends.
    pub fn watching(&self, frame: u32, was_active: bool) -> bool {
        self.pair.is_some_and(|(_, seen)| frame.wrapping_sub(seen) <= ARM_FRAMES || was_active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_gauges_on_one_component_then_continuing_reads() {
        let mut g = Gauges::new();
        g.observe(1, Some(LEFT), Some("SCRIPT_RT"), 100);
        assert!(!g.watching(100, false));
        g.observe(1, Some(LEFT), Some(RIGHT), 101);
        assert!(g.watching(102, false));
        g.observe(2, None, None, 103);
        assert!(g.watching(150, false));
        assert!(!g.watching(162, false));
        assert!(g.watching(162, true));
        g.observe(1, None, Some(RIGHT), 151);
        assert!(!g.watching(151, true));
    }
}
