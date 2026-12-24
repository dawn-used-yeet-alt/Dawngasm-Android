//! High-precision animation primitives matching Compose `SpringSpec` and `tween`.
//!
//! Uses a closed-step semi-implicit Euler spring integrator clamped to 50 ms max
//! dt per frame so animations remain rock-solid at 30 Hz, 60 Hz, 120 Hz, or
//! 240 Hz without overshoot explosions on frame drops.

use egui::Color32;

/// Mirrors Jetpack Compose `androidx.compose.animation.core.Spring`.
#[derive(Debug, Clone, Copy)]
pub struct SpringSpec {
    pub damping_ratio: f32,
    pub stiffness: f32,
}

impl SpringSpec {
    pub const DAMPING_RATIO_MEDIUM_BOUNCY: f32 = 0.5;
    pub const DAMPING_RATIO_LOW_BOUNCY: f32 = 0.75;
    pub const DAMPING_RATIO_NO_BOUNCY: f32 = 1.0;

    pub const STIFFNESS_MEDIUM: f32 = 1500.0;
    pub const STIFFNESS_MEDIUM_LOW: f32 = 400.0;
    pub const STIFFNESS_LOW: f32 = 200.0;

    pub const fn new(damping_ratio: f32, stiffness: f32) -> Self {
        Self {
            damping_ratio,
            stiffness,
        }
    }

    /// Exact match for `TrackCard` press scale spring.
    pub const CARD_PRESS: Self = Self::new(Self::DAMPING_RATIO_MEDIUM_BOUNCY, Self::STIFFNESS_MEDIUM_LOW);
    /// Exact match for `TrackCard` heart bounce spring.
    pub const HEART_BOUNCE: Self = Self::new(Self::DAMPING_RATIO_MEDIUM_BOUNCY, Self::STIFFNESS_MEDIUM);
    /// Exact match for `TrackCard` expand progress / `PillTabs` indicator / `MiniPlayer` enter.
    pub const LOW_BOUNCY_MED_LOW: Self = Self::new(Self::DAMPING_RATIO_LOW_BOUNCY, Self::STIFFNESS_MEDIUM_LOW);
    /// Exact match for `MiniPlayer` corner radius & `TrackCard` content size.
    pub const SNAPPY_BOUNCY: Self = Self::new(0.6, 900.0);
    /// Exact match for `MiniPlayer` exit slide.
    pub const EXIT_SLIDE: Self = Self::new(0.85, 700.0);
    /// Exact match for `SearchFab` press scale.
    pub const FAB_PRESS: Self = Self::new(Self::DAMPING_RATIO_MEDIUM_BOUNCY, Self::STIFFNESS_MEDIUM);
    /// Exact match for `SearchRow` icon scaleIn.
    pub const SEARCH_CHIP_POP: Self = Self::new(0.6, 800.0);
}

/// Stateful spring-animated float value.
#[derive(Debug, Clone, Copy)]
pub struct SpringValue {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
}

impl SpringValue {
    pub fn new(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
        }
    }

    /// Advances the spring toward `target` and returns `true` if still animating
    /// (caller should call `ctx.request_repaint()`).
    pub fn animate_to(&mut self, target: f32, spec: SpringSpec, dt: f32) -> bool {
        self.target = target;
        let dt = dt.clamp(0.0, 0.05);
        if dt <= 0.0 {
            return self.is_active();
        }

        // Sub-step for numerical stability at high stiffness (e.g. 900-1500).
        let sub_steps = 4;
        let h = dt / sub_steps as f32;
        let omega = spec.stiffness.sqrt();
        let c = 2.0 * spec.damping_ratio * omega;

        for _ in 0..sub_steps {
            let disp = self.value - self.target;
            let accel = -spec.stiffness * disp - c * self.velocity;
            self.velocity += accel * h;
            self.value += self.velocity * h;
        }

        if (self.value - self.target).abs() < 0.001 && self.velocity.abs() < 0.001 {
            self.value = self.target;
            self.velocity = 0.0;
            false
        } else {
            true
        }
    }

    pub fn is_active(&self) -> bool {
        (self.value - self.target).abs() >= 0.001 || self.velocity.abs() >= 0.001
    }
}

/// Exponentially smoothed tween approximation with duration in seconds.
#[derive(Debug, Clone, Copy)]
pub struct TweenValue {
    pub value: f32,
    pub target: f32,
}

impl TweenValue {
    pub fn new(initial: f32) -> Self {
        Self {
            value: initial,
            target: initial,
        }
    }

    pub fn animate_to(&mut self, target: f32, duration_secs: f32, dt: f32) -> bool {
        self.target = target;
        if duration_secs <= 0.0 {
            self.value = target;
            return false;
        }
        let step = (dt.clamp(0.0, 0.05) / duration_secs).min(1.0);
        if (self.value - target).abs() <= step {
            self.value = target;
            false
        } else if self.value < target {
            self.value = (self.value + step).min(target);
            true
        } else {
            self.value = (self.value - step).max(target);
            true
        }
    }
}

/// Linearly interpolates between two `Color32` values in premultiplied RGBA.
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round() as u8,
    )
}

#[allow(dead_code)]
pub fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_to_target() {
        let mut s = SpringValue::new(0.0);
        let mut still_active = true;
        for _ in 0..240 {
            still_active = s.animate_to(1.0, SpringSpec::CARD_PRESS, 1.0 / 60.0);
            if !still_active {
                break;
            }
        }
        assert!(!still_active);
        assert!((s.value - 1.0).abs() < 0.002);
    }

    #[test]
    fn tween_reaches_target_in_duration() {
        let mut t = TweenValue::new(0.0);
        for _ in 0..20 {
            t.animate_to(1.0, 0.18, 0.016);
        }
        assert_eq!(t.value, 1.0);
    }

    #[test]
    fn lerp_color_midpoints() {
        let a = Color32::from_rgba_unmultiplied(0, 0, 0, 255);
        let b = Color32::from_rgba_unmultiplied(200, 100, 50, 255);
        let mid = lerp_color(a, b, 0.5);
        assert_eq!(mid.r(), 100);
        assert_eq!(mid.g(), 50);
        assert_eq!(mid.b(), 25);
    }
}
