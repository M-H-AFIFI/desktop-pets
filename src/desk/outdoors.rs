//! The season above the dock or panel: one see-through window on each screen
//! the pets live on, behind them and out of the way of clicks.

use super::{Backend, Floor};
use crate::air::{Air, HIGH, STEP};
use crate::raster::Canvas;
use crate::season::Season;

struct Strip {
    win: usize,
    at: Floor,
    air: Air,
    canvas: Canvas,
}

impl Strip {
    fn show<B: Backend>(&mut self, sys: &mut B) {
        let w = self.canvas.w as usize;
        self.air.paint(&mut self.canvas.px, w, self.at.scale as usize);
        sys.show(self.win, &self.canvas, self.at.left as i32, self.at.y as i32 - self.canvas.h);
    }
}

#[derive(Default)]
pub struct Outdoors {
    strips: Vec<Strip>,
    owed: f32,
}

impl Outdoors {
    /// Makes sure there's weather over exactly these floors. Ones that were
    /// already there carry on as they were.
    pub fn over<B: Backend>(&mut self, sys: &mut B, season: Option<Season>, floors: &[Floor], seed: u64) {
        let keep = |s: &Strip| Some(s.air.season) == season && floors.contains(&s.at);
        for gone in self.strips.iter().filter(|s| !keep(s)) {
            sys.close(gone.win);
        }
        self.strips.retain(keep);
        let Some(season) = season else { return };
        for (i, &at) in floors.iter().enumerate() {
            let cells = (at.right - at.left) / at.scale;
            if cells < 20.0 || self.strips.iter().any(|s| s.at == at) {
                continue;
            }
            let win = sys.new_window(season.title());
            sys.set_clickable(win, false);
            let air = Air::new(season, cells as usize, seed.wrapping_add(i as u64));
            let canvas = Canvas::new((at.right - at.left) as i32, HIGH as i32 * at.scale as i32);
            let mut strip = Strip { win, at, air, canvas };
            strip.show(sys);
            self.strips.push(strip);
        }
    }

    pub fn any(&self) -> bool {
        !self.strips.is_empty()
    }

    /// Moves everything along, ten times a second at most. `feet` are the
    /// pets on the ground: who, where, and which floor.
    pub fn tick<B: Backend>(&mut self, sys: &mut B, dt: f32, night: bool, feet: &[(usize, f32, Floor)]) {
        if self.strips.is_empty() {
            return;
        }
        self.owed += dt;
        if self.owed < STEP {
            return;
        }
        self.owed = (self.owed - STEP).min(STEP);
        for s in &mut self.strips {
            for (who, x, _) in feet.iter().filter(|f| f.2 == s.at) {
                s.air.tread(*who, ((x - s.at.left) / s.at.scale) as i32);
            }
            s.air.step(STEP, night);
            s.show(sys);
        }
    }

    pub fn hide<B: Backend>(&self, sys: &mut B, hidden: bool) {
        for s in &self.strips {
            sys.set_visible(s.win, !hidden);
        }
    }

    /// Back on top of other windows. The pets go on top of this right after.
    pub fn raise<B: Backend>(&self, sys: &mut B) {
        for s in &self.strips {
            sys.raise(s.win);
        }
    }

    pub fn close<B: Backend>(&mut self, sys: &mut B) {
        for s in self.strips.drain(..) {
            sys.close(s.win);
        }
    }
}
