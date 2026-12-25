use std::f32::consts::FRAC_PI_4;

/// Visual 3D cylindrical projection for one visible slot on the rotating digital answer drum.
#[derive(Debug, Clone, PartialEq)]
pub struct DrumSlotProjection {
    pub value: Option<u8>,
    pub label: String,
    pub y_offset_px: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub alpha: f32,
    pub is_selected: bool,
}

/// Cyclic volumetric digital answer roller (`?`, `0`, `1`, ..., `10`), adapted directly from
/// SkyClock's `RollerWheel` with `+`/`-` stepping, wheel scrolling, drag inertia, and magnetic snap.
#[derive(Debug, Clone)]
pub struct AnswerRoller {
    values: Vec<Option<u8>>,
    selected_index: usize,
    continuous_pos: f32,
    is_dragging: bool,
    velocity: f32,
    drag_idle_sec: f32,
    wheel_accumulator: f32,
    pixels_per_step: f32,
}

impl Default for AnswerRoller {
    fn default() -> Self {
        Self::new_0_to_10()
    }
}

impl AnswerRoller {
    const MIN_FLING_VELOCITY: f32 = 1.8;
    const MAX_FLING_VELOCITY: f32 = 26.0;
    const STOP_FLING_VELOCITY: f32 = 1.1;
    const INERTIA_DECAY_RATE: f32 = 4.6;
    const INERTIA_LINEAR_BRAKE: f32 = 1.2;

    /// Builds the standard arithmetic drum: `[None ("?"), Some(0), Some(1), ..., Some(10)]`.
    pub fn new_0_to_10() -> Self {
        let mut values = Vec::with_capacity(12);
        values.push(None);
        for n in 0..=10 {
            values.push(Some(n));
        }
        Self {
            values,
            selected_index: 0,
            continuous_pos: 0.0,
            is_dragging: false,
            velocity: 0.0,
            drag_idle_sec: 0.0,
            wheel_accumulator: 0.0,
            pixels_per_step: 36.0,
        }
    }

    /// Resets the drum to neutral `"?"` for a fresh question.
    pub fn reset_to_unset(&mut self) {
        self.selected_index = 0;
        self.continuous_pos = 0.0;
        self.is_dragging = false;
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        self.wheel_accumulator = 0.0;
    }

    pub fn selected_value(&self) -> Option<u8> {
        self.values[self.selected_index]
    }

    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn is_dragging(&self) -> bool {
        self.is_dragging
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Directly selects a number `0..=10` (e.g. from desktop keyboard shortcut).
    pub fn select_number(&mut self, num: u8) -> bool {
        let target = Some(num.min(10));
        if let Some(idx) = self.values.iter().position(|&v| v == target) {
            let changed = idx != self.selected_index;
            self.selected_index = idx;
            self.velocity = 0.0;
            self.drag_idle_sec = 0.0;
            return changed;
        }
        false
    }

    pub fn step_by(&mut self, delta: i32) -> bool {
        let n = self.values.len() as i32;
        if n <= 1 || delta == 0 {
            return false;
        }
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        let next = (self.selected_index as i32 + delta).rem_euclid(n) as usize;
        if next != self.selected_index {
            self.selected_index = next;
            true
        } else {
            false
        }
    }

    pub fn apply_scroll(&mut self, delta_y: f32, is_pixel_unit: bool) -> i32 {
        if self.values.len() <= 1 || delta_y.abs() < 1e-4 {
            return 0;
        }
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        if !is_pixel_unit && delta_y.abs() >= 0.85 {
            self.wheel_accumulator = 0.0;
            let whole = delta_y.round() as i32;
            if whole != 0 {
                self.step_by(whole);
            }
            return whole;
        }
        let step_delta = if is_pixel_unit {
            delta_y / 24.0
        } else {
            delta_y * 2.5
        };
        if self.wheel_accumulator != 0.0 && self.wheel_accumulator.signum() != step_delta.signum() {
            self.wheel_accumulator = 0.0;
        }
        self.wheel_accumulator += step_delta;
        let whole = self.wheel_accumulator.trunc() as i32;
        if whole != 0 {
            self.wheel_accumulator -= whole as f32;
            self.step_by(whole);
        }
        whole
    }

    pub fn begin_drag(&mut self) {
        if self.velocity == 0.0 {
            self.continuous_pos = self.selected_index as f32;
        }
        self.is_dragging = true;
        self.velocity = 0.0;
        self.drag_idle_sec = 0.0;
        self.wheel_accumulator = 0.0;
    }

    pub fn drag_delta_y_with_dt(&mut self, delta_y_px: f32, dt: f32) -> bool {
        let n = self.values.len();
        if n <= 1 {
            return false;
        }
        self.is_dragging = true;
        let nf = n as f32;
        let step_delta = -delta_y_px / self.pixels_per_step;
        self.continuous_pos = (self.continuous_pos + step_delta).rem_euclid(nf);

        if step_delta.abs() > 1e-4 {
            let sample_dt = dt.clamp(0.008, 0.08);
            let instant_v =
                (step_delta / sample_dt).clamp(-Self::MAX_FLING_VELOCITY, Self::MAX_FLING_VELOCITY);
            if self.velocity != 0.0 && self.velocity.signum() != instant_v.signum() {
                self.velocity = instant_v;
            } else {
                self.velocity = self.velocity * 0.55 + instant_v * 0.45;
            }
            self.drag_idle_sec = 0.0;
        }

        let snapped = (self.continuous_pos.round() as i32).rem_euclid(n as i32) as usize;
        if snapped != self.selected_index {
            self.selected_index = snapped;
            true
        } else {
            false
        }
    }

    pub fn end_drag(&mut self) {
        if !self.is_dragging {
            return;
        }
        self.is_dragging = false;
        if self.drag_idle_sec > 0.075 || self.velocity.abs() < Self::MIN_FLING_VELOCITY {
            self.velocity = 0.0;
        }
    }

    /// Advances inertial coasting and shortest-arc magnetic spring snap.
    /// Returns `true` if a new slot crossed center while coasting (for tick SFX).
    pub fn tick(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0.0, 0.05);
        let n = self.values.len();
        if n <= 1 {
            return false;
        }
        let nf = n as f32;

        if self.is_dragging {
            self.drag_idle_sec += dt;
            if self.drag_idle_sec > 0.09 {
                self.velocity *= (-14.0 * dt).exp();
            }
            return false;
        }

        if self.velocity.abs() > 0.0 {
            self.continuous_pos = (self.continuous_pos + self.velocity * dt).rem_euclid(nf);
            let sign = self.velocity.signum();
            let mag = (self.velocity.abs() * (-Self::INERTIA_DECAY_RATE * dt).exp()
                - Self::INERTIA_LINEAR_BRAKE * dt)
                .max(0.0);
            if mag < Self::STOP_FLING_VELOCITY {
                self.velocity = 0.0;
            } else {
                self.velocity = sign * mag;
            }
            let snapped = (self.continuous_pos.round() as i32).rem_euclid(n as i32) as usize;
            if snapped != self.selected_index {
                self.selected_index = snapped;
                return true;
            }
            return false;
        }

        // Smooth shortest-arc magnetic spring toward `selected_index`.
        let target = self.selected_index as f32;
        let mut diff = target - self.continuous_pos;
        if diff > nf * 0.5 {
            diff -= nf;
        } else if diff < -nf * 0.5 {
            diff += nf;
        }
        if diff.abs() < 0.002 {
            self.continuous_pos = target;
        } else {
            let factor = 1.0 - (-18.0 * dt).exp();
            self.continuous_pos = (self.continuous_pos + diff * factor).rem_euclid(nf);
        }
        false
    }

    /// Projects the 5 slots around the current center (`-2..=+2`) onto a curved 3D cylinder.
    pub fn project_visible_slots(&self, drum_radius_px: f32) -> [DrumSlotProjection; 5] {
        let n = self.values.len() as i32;
        let nf = n as f32;
        let center_idx = (self.continuous_pos.round() as i32).rem_euclid(n);

        std::array::from_fn(|i| {
            let rel = i as i32 - 2;
            let idx = (center_idx + rel).rem_euclid(n) as usize;
            let mut delta = idx as f32 - self.continuous_pos;
            if delta > nf * 0.5 {
                delta -= nf;
            } else if delta < -nf * 0.5 {
                delta += nf;
            }
            let theta = (delta * FRAC_PI_4 * 0.86).clamp(-1.42, 1.42);
            let cos_t = theta.cos().max(0.05);
            let y_offset_px = theta.sin() * drum_radius_px;
            let scale_y = cos_t;
            let scale_x = 0.84 + 0.16 * cos_t;
            let alpha = (cos_t * cos_t).clamp(0.12, 1.0);
            let value = self.values[idx];
            let label = match value {
                Some(v) => v.to_string(),
                None => "?".to_string(),
            };
            DrumSlotProjection {
                value,
                label,
                y_offset_px,
                scale_x,
                scale_y,
                alpha,
                is_selected: idx == self.selected_index && delta.abs() < 0.45,
            }
        })
    }
}
