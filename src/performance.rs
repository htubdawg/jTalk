use crate::Plan;

/// A dialogue or score plan with the controls needed to render its performance.
pub struct Performance {
    pub(crate) plan: Plan,
    pub(crate) accents: Vec<f64>,
    pub(crate) notes: Option<Vec<SungNote>>,
    pub(crate) dynamics: Vec<DynamicPoint>,
}

impl Performance {
    /// Inspect the phone, pitch and cue times.
    pub fn plan(&self) -> &Plan {
        &self.plan
    }

    pub(crate) fn dynamic_db(&self, time: f64, index: &mut usize) -> f64 {
        while *index + 1 < self.dynamics.len() && self.dynamics[*index + 1].time <= time {
            *index += 1;
        }
        let Some(left) = self.dynamics.get(*index) else {
            return 0.0;
        };
        if time < left.time {
            return 0.0;
        }
        let Some(right) = self.dynamics.get(*index + 1).filter(|point| point.ramp) else {
            return left.db;
        };
        left.db
            + (right.db - left.db) * ((time - left.time) / (right.time - left.time)).clamp(0.0, 1.0)
    }
}

pub(crate) struct SungNote {
    pub start: f64,
    pub end: f64,
}

pub(crate) struct DynamicPoint {
    pub time: f64,
    pub db: f64,
    /// Interpolate from the previous dynamic marking.
    pub ramp: bool,
}
