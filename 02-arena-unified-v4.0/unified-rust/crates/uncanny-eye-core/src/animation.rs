//! Spring-driven ballistic saccades, fixational microsaccades, natural blink envelopes,
//! enhanced Love pupil dilation, pupillary light reflex, breathing, and physical teardrops.

use crate::anatomy::aperture_lower_at;
use crate::behavior::BehaviorEngine;
use crate::emotions::EmotionEngine;
use crate::math::{clamp, exp_approach, lerp, smoother, Rng, TAU};
use crate::types::{EyeConfig, EyePose, TearDrop};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlinkPhase {
    Idle,
    Closing,
    Hold,
    Opening,
}

/// Nictitating-membrane (third eyelid) sweep envelope — restored from the original
/// Interactive Terminal Eye (`MembranePhase` in root `src/eye/animation.ts`).
#[derive(Clone, Copy, PartialEq)]
enum MembranePhase {
    Idle,
    In,
    Out,
}

pub struct AnimationEngine {
    pub emotions: EmotionEngine,
    pub behavior: BehaviorEngine,
    pub time: f32,
    pub blink_count: u32,
    pub near_focus: f32,
    pub paused: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub vel_yaw: f32,
    pub vel_pitch: f32,
    pub pupil: f32,
    pub lid: f32,
    pub tear_pool: f32,

    rng: Rng,
    pupil_goal: f32,
    moisture: f32,
    flinch: f32,
    arousal: f32,
    sleep: f32,
    pulse_phase: f32,
    breath_phase: f32,

    blink_phase: BlinkPhase,
    blink_t: f32,
    blink_closing: f32,
    blink_hold: f32,
    blink_opening: f32,
    blink_depth: f32,
    blink_lid: f32,
    queued_blinks: u8,
    queued_slow: f32,
    blink_just_closed: bool,

    mem_phase: MembranePhase,
    mem_t: f32,
    mem_strength: f32,
    mem_speed: f32,
    mem_dir: f32,
    mem_sweep: f32,

    tears: Vec<TearDrop>,
    tear_cooldown: f32,

    drift_x: f32,
    drift_y: f32,
    micro_x: f32,
    micro_y: f32,
    next_micro: f32,

    boot_start: f32,
    booted: bool,
    last_pose: Option<EyePose>,
}

impl AnimationEngine {
    pub fn new(seed: u32) -> Self {
        Self {
            emotions: EmotionEngine::new(),
            behavior: BehaviorEngine::new(seed),
            time: 0.0,
            blink_count: 0,
            near_focus: 0.0,
            paused: false,
            yaw: 0.02,
            pitch: 0.06,
            vel_yaw: 0.0,
            vel_pitch: 0.0,
            pupil: 0.38,
            lid: 0.0,
            tear_pool: 0.0,
            rng: Rng::new(seed),
            pupil_goal: 0.38,
            moisture: 0.88,
            flinch: 0.0,
            arousal: 0.0,
            sleep: 0.0,
            pulse_phase: 0.0,
            breath_phase: 0.0,
            blink_phase: BlinkPhase::Idle,
            blink_t: 0.0,
            blink_closing: 0.09,
            blink_hold: 0.04,
            blink_opening: 0.22,
            blink_depth: 1.0,
            blink_lid: 1.0,
            queued_blinks: 0,
            queued_slow: 1.0,
            blink_just_closed: false,
            mem_phase: MembranePhase::Idle,
            mem_t: 0.0,
            mem_strength: 0.9,
            mem_speed: 1.0,
            mem_dir: -1.0,
            mem_sweep: 0.0,
            tears: Vec::with_capacity(4),
            tear_cooldown: 0.8,
            drift_x: 0.0,
            drift_y: 0.0,
            micro_x: 0.0,
            micro_y: 0.0,
            next_micro: 0.45,
            boot_start: 0.0,
            booted: false,
            last_pose: None,
        }
    }

    pub fn reseed(&mut self, seed: u32) {
        self.rng = Rng::new(seed);
        self.behavior.reseed(seed);
    }

    pub fn reboot(&mut self) {
        self.boot_start = self.time;
        self.booted = false;
        self.sleep = 0.0;
        // Original root reboot does an awakening third-eyelid sweep.
        self.nictitate(0.82, 0.72, -1.0);
    }

    /// Immediately skips the wake-up eyelid animation (used for thumbnails, CLI `--once`, and tests).
    pub fn force_open(&mut self) {
        self.boot_start = self.time - 5.0;
        self.booted = true;
        self.sleep = 0.0;
        self.blink_phase = BlinkPhase::Idle;
        self.blink_lid = 1.0;
        self.lid = 1.0;
        self.yaw = 0.0;
        self.pitch = 0.0;
        self.drift_x = 0.0;
        self.drift_y = 0.0;
        self.micro_x = 0.0;
        self.micro_y = 0.0;
        self.vel_yaw = 0.0;
        self.vel_pitch = 0.0;
    }

    pub fn blink(&mut self, depth: f32, slow: f32) {
        if self.blink_phase != BlinkPhase::Idle {
            self.queued_blinks = (self.queued_blinks + 1).min(2);
            self.queued_slow = slow;
            return;
        }
        let s = slow * self.emotions.current.blink_slow * self.rng.range(0.86, 1.18);
        self.blink_phase = BlinkPhase::Closing;
        self.blink_t = 0.0;
        self.blink_depth = clamp(depth, 0.25, 1.0);
        self.blink_closing = self.rng.range(0.06, 0.10) * s.sqrt();
        self.blink_hold = self.rng.range(0.014, 0.06) * s
            + if matches!(self.emotions.target, crate::types::EmotionId::Sleepy)
                && self.rng.next_f32() < 0.34
            {
                self.rng.range(0.24, 0.90)
            } else {
                0.0
            };
        self.blink_opening = self.rng.range(0.14, 0.25) * s;
        self.blink_count += 1;
    }

    pub fn double_blink(&mut self) {
        self.blink(1.0, 0.85);
        self.queued_blinks = self.queued_blinks.max(1);
        self.queued_slow = 0.85;
    }

    /// Trigger a translucent nictitating-membrane (third eyelid) sweep — restored from
    /// the original Interactive Terminal Eye (`nictitate(strength, speed, dir)`).
    pub fn nictitate(&mut self, strength: f32, speed: f32, dir: f32) {
        if self.mem_phase != MembranePhase::Idle {
            return;
        }
        self.mem_phase = MembranePhase::In;
        self.mem_t = 0.0;
        self.mem_strength = clamp(strength, 0.25, 1.0);
        self.mem_speed = clamp(speed, 0.35, 2.2);
        self.mem_dir = if dir >= 0.0 { 1.0 } else { -1.0 };
    }

    pub fn clear_tears(&mut self) {
        self.tears.clear();
    }

    pub fn trigger_tear(&mut self, config: &EyeConfig) {
        self.tear_pool = self.tear_pool.max(0.92);
        self.moisture = self.moisture.max(1.38);
        self.spawn_tear(config, true);
    }

    pub fn flinch_stimulus(&mut self, amount: f32, arousal_boost: f32) {
        self.flinch = clamp(self.flinch.max(amount), 0.0, 1.0);
        self.arousal = clamp(self.arousal + arousal_boost, 0.0, 1.0);
    }

    fn spawn_tear(&mut self, config: &EyeConfig, immediate: bool) {
        if self.tears.len() >= 3 {
            return;
        }
        let anchor_t = if config.anatomy.is_human() {
            if self.rng.next_f32() < 0.68 {
                self.rng.range(0.22, 0.35)
            } else {
                self.rng.range(0.56, 0.72)
            }
        } else {
            self.rng.range(0.36, 0.62)
        };
        let probe = self.make_probe_pose(config);
        let mid_ap = aperture_lower_at(config.anatomy, 0.0, &probe, config);
        let ox = lerp(mid_ap.left_x, mid_ap.right_x, anchor_t);
        let ap = aperture_lower_at(config.anatomy, ox, &probe, config);
        let oy = ap.lower + 0.015;
        self.tears.push(TearDrop {
            anchor_t,
            x: ox,
            drop_y: if immediate { 0.04 } else { 0.0 },
            vy: if immediate { 0.08 } else { 0.0 },
            radius: self.rng.range(0.056, 0.076),
            detached: immediate,
            cling: if immediate { 1.0 } else { 0.0 },
            phase: self.rng.range(0.0, TAU),
            alpha: 1.0,
            origin_x: ox,
            origin_y: oy,
            trail_alpha: 0.92,
        });
    }

    fn make_probe_pose(&self, config: &EyeConfig) -> EyePose {
        EyePose {
            time: self.time,
            yaw: self.yaw,
            pitch: self.pitch,
            vel_yaw: 0.0,
            vel_pitch: 0.0,
            lid: self.lid.max(0.4),
            profile: self.emotions.current,
            pupil: self.pupil,
            moisture: self.moisture,
            tear_pool: self.tear_pool,
            tears: Vec::new(),
            exposure: 0.76 + config.light * 0.4,
            flinch: 0.0,
            breath: 0.0,
            pulse_phase: 0.0,
            tremor_x: 0.0,
            tremor_y: 0.0,
            intensity: self.emotions.intensity,
            third_lid: 0.0,
            third_lid_dir: -1.0,
        }
    }

    fn update_tears(&mut self, dt: f32, config: &EyeConfig, tear_rate: f32, pose: &EyePose) {
        if tear_rate > 0.04 {
            let target_pool = clamp(0.45 + tear_rate * 0.58, 0.0, 1.0);
            self.tear_pool = exp_approach(self.tear_pool, target_pool, dt, 1.55);
            self.tear_cooldown -= dt * (0.55 + tear_rate * 0.65);
            let has_clinging = self.tears.iter().any(|d| !d.detached);
            if self.tear_pool > 0.62
                && self.tear_cooldown <= 0.0
                && !has_clinging
                && self.tears.len() < 2
            {
                self.spawn_tear(config, false);
                self.tear_cooldown = self.rng.range(2.8, 4.8);
            }
        } else {
            self.tear_pool = exp_approach(self.tear_pool, 0.0, dt, 1.6);
            self.tear_cooldown = self.tear_cooldown.min(1.0);
        }

        if self.tears.is_empty() {
            self.blink_just_closed = false;
            return;
        }
        let mid_ap = aperture_lower_at(config.anatomy, 0.0, pose, config);
        let mut i = self.tears.len();
        while i > 0 {
            i -= 1;
            let d = &mut self.tears[i];
            let ax = lerp(mid_ap.left_x, mid_ap.right_x, d.anchor_t);
            let ap = aperture_lower_at(config.anatomy, ax, pose, config);
            d.origin_x = ax;
            if !d.detached {
                d.origin_y = ap.lower + 0.015;
                d.x = ax;
                d.cling += dt * (0.52 + tear_rate * 0.36);
                d.drop_y = 0.048 * smoother(d.cling);
                if d.cling >= 1.0 || (self.blink_just_closed && d.cling > 0.32) {
                    d.detached = true;
                    d.cling = 1.0;
                    d.vy = 0.09;
                    self.tear_pool = (self.tear_pool - 0.28).max(0.42 * tear_rate);
                }
            } else {
                let friction = 0.72 + 0.28 * (self.time * 4.2 + d.phase + d.drop_y * 9.0).sin();
                let accel = (0.52 + d.drop_y * 0.45) * friction;
                d.vy = clamp(d.vy + accel * dt, 0.08, 0.92);
                d.drop_y += d.vy * dt;
                let side_sign = if d.anchor_t < 0.45 { -1.0 } else { 1.0 };
                d.x = d.origin_x
                    + side_sign
                        * 0.065
                        * clamp(d.drop_y * 1.4, 0.0, core::f32::consts::FRAC_PI_2 * 1.3).sin()
                    + (d.drop_y * 6.5 + d.phase).sin() * 0.016;
                if d.drop_y > 0.78 {
                    d.alpha = clamp(1.0 - (d.drop_y - 0.78) / 0.48, 0.0, 1.0);
                    d.trail_alpha = exp_approach(d.trail_alpha, 0.0, dt, 1.4);
                }
                if d.drop_y > 1.32 && d.trail_alpha < 0.06 {
                    self.tears.remove(i);
                }
            }
        }
        self.blink_just_closed = false;
    }

    pub fn step(&mut self, dt_raw: f32, config: &EyeConfig) -> EyePose {
        if self.paused {
            if let Some(ref last) = self.last_pose {
                return last.clone();
            }
        }
        let dt = clamp(dt_raw, 0.001, 0.05) * clamp(config.speed, 0.15, 3.0);
        self.time += dt;
        let t = self.time;

        self.emotions
            .update(dt, config.auto_return, config.smoothness);
        let profile = self.emotions.current;

        let active_emotion = self.emotions.target;
        let is_dream = active_emotion == crate::types::EmotionId::Dream;
        let sm = clamp(config.smoothness, 0.3, 2.2);
        self.sleep = exp_approach(
            self.sleep,
            if is_dream { 1.0 } else { 0.0 },
            dt,
            (if is_dream { 0.68 } else { 0.34 }) * sm,
        );
        self.flinch = exp_approach(self.flinch, 0.0, dt, 0.30);
        self.arousal = exp_approach(self.arousal, 0.0, dt, 2.8);
        self.moisture = exp_approach(self.moisture, profile.moisture * 0.86, dt, 2.8);

        self.pulse_phase += dt * profile.iris_pulse_freq;
        let breath_rate = if is_dream {
            0.4
        } else if active_emotion == crate::types::EmotionId::Sadness {
            0.42
        } else {
            lerp(0.55, 1.25, clamp(profile.hood_tension, 0.0, 1.0))
        };
        self.breath_phase += dt * breath_rate;

        self.behavior.micro_restless = config.micro_restless;
        let decision = self.behavior.update(
            t,
            dt,
            self.yaw,
            self.pitch,
            config.behavior,
            active_emotion,
            &profile,
            config.blink_rate,
            config.organicity,
            self.emotions.freeze_remaining > 0.0,
            self.blink_phase == BlinkPhase::Idle,
            self.sleep,
        );
        if let Some((depth, slow)) = decision.trigger_blink {
            self.blink(depth, slow);
            if depth >= 0.95 && self.rng.next_f32() < 0.12 * clamp(config.organicity, 0.0, 1.0) {
                self.queued_blinks = 1;
                self.queued_slow = 0.88;
            }
        }
        if let Some((strength, speed, dir)) = decision.trigger_membrane {
            self.nictitate(strength, speed, dir);
        }

        // Ballistic spring saccades — phase-portrait damped springs ported from
        // `3d-best-eye-v4-2nd-try` (omega ∝ saccade_speed/√smoothness, zeta = 0.9,
        // velocity-conserving semi-implicit substeps with velocity clamps).
        let omega = 13.5 * clamp(profile.saccade_speed, 0.25, 2.6) / sm.sqrt();
        let zeta = if profile.saccade_speed > 1.7 {
            0.86
        } else {
            0.9
        };
        let substeps = (((dt / 0.004).ceil() as usize).max(4)).min(64);
        let h = dt / substeps as f32;
        for _ in 0..substeps {
            let ay = omega * omega * (decision.target_yaw - self.yaw) - 2.0 * zeta * omega * self.vel_yaw;
            let ap = omega * omega * (decision.target_pitch - self.pitch)
                - 2.0 * zeta * omega * self.vel_pitch;
            self.vel_yaw = clamp(self.vel_yaw + ay * h, -12.0, 12.0);
            self.vel_pitch = clamp(self.vel_pitch + ap * h, -10.0, 10.0);
            self.yaw = clamp(self.yaw + self.vel_yaw * h, -0.82, 0.82);
            self.pitch = clamp(self.pitch + self.vel_pitch * h, -0.52, 0.52);
        }

        // Fixational drift & microsaccades
        let org = clamp(config.organicity, 0.0, 1.4);
        let jit = 0.01 * org + profile.gaze_jitter * 0.026 * (0.4 + 0.6 * org);
        let gx = self.rng.gauss() * jit;
        let gy = self.rng.gauss() * jit * 0.76;
        self.drift_x = exp_approach(self.drift_x, gx, dt, 0.55);
        self.drift_y = exp_approach(self.drift_y, gy, dt, 0.55);
        if t >= self.next_micro {
            self.micro_x = self.rng.gauss() * jit * 1.1;
            self.micro_y = self.rng.gauss() * jit * 0.82;
            self.next_micro = t + self.rng.range(0.24, 1.55) / (0.6 + profile.gaze_jitter * 2.1);
        }
        self.micro_x = exp_approach(self.micro_x, 0.0, dt, 0.42);
        self.micro_y = exp_approach(self.micro_y, 0.0, dt, 0.42);

        // Blink envelope
        match self.blink_phase {
            BlinkPhase::Idle => {}
            BlinkPhase::Closing => {
                self.blink_t += dt;
                let p = clamp(self.blink_t / self.blink_closing, 0.0, 1.0);
                self.blink_lid = 1.0 - self.blink_depth * smoother(p.powf(0.78));
                if p >= 1.0 {
                    self.blink_phase = BlinkPhase::Hold;
                    self.blink_t = 0.0;
                    self.moisture = self.moisture.max(profile.moisture * 1.12);
                    if self.blink_depth > 0.75 {
                        self.blink_just_closed = true;
                    }
                }
            }
            BlinkPhase::Hold => {
                self.blink_t += dt;
                if self.blink_t >= self.blink_hold {
                    self.blink_phase = BlinkPhase::Opening;
                    self.blink_t = 0.0;
                }
            }
            BlinkPhase::Opening => {
                self.blink_t += dt;
                let p = clamp(self.blink_t / self.blink_opening, 0.0, 1.0);
                self.blink_lid = 1.0 - self.blink_depth + self.blink_depth * smoother(p);
                if p >= 1.0 {
                    self.blink_phase = BlinkPhase::Idle;
                    self.blink_lid = 1.0;
                    if self.queued_blinks > 0 {
                        self.queued_blinks -= 1;
                        let qs = self.queued_slow;
                        self.blink(1.0, qs);
                    }
                }
            }
        }

        // Translucent nictitating membrane (third eyelid) sweep envelope —
        // restored from the original Interactive Terminal Eye.
        if self.mem_phase != MembranePhase::Idle {
            self.mem_t += dt * self.mem_speed;
            if self.mem_phase == MembranePhase::In {
                let p = clamp(self.mem_t / 0.14, 0.0, 1.0);
                self.mem_sweep = self.mem_strength * smoother(p.powf(0.72));
                if p >= 1.0 {
                    self.mem_phase = MembranePhase::Out;
                    self.mem_t = 0.0;
                    self.moisture = self.moisture.max(profile.moisture * 1.05);
                }
            } else {
                let p = clamp(self.mem_t / 0.34, 0.0, 1.0);
                self.mem_sweep = self.mem_strength * (1.0 - smoother(p));
                if p >= 1.0 {
                    self.mem_phase = MembranePhase::Idle;
                    self.mem_sweep = 0.0;
                }
            }
        }

        // Enhanced pupil sizing: light reflex + hippus + configurable Love dilation (fills almost whole iris!)
        let base_pupil = if config.anatomy.is_human() {
            profile.human_pupil_size
        } else {
            profile.pupil_size
        };
        let hippus = ((t * 1.85 + (t * 0.47).sin() * 2.1).sin() * (0.007 + profile.tremor * 0.012)
            + (t * 0.33).sin() * 0.006)
            * (0.35 + 0.65 * org);
        let light_shift = lerp(0.095, -0.085, clamp(config.light, 0.0, 1.0).powf(0.8));
        let mut raw_pupil = (base_pupil + light_shift + self.arousal * 0.06 + self.flinch * 0.04
            - self.near_focus * 0.03
            + hippus)
            * clamp(config.pupil_scale, 0.4, 2.0);

        // Apply dramatic configurable Love / Affection pupil dilation (clamped safely <= 0.89 inside iris!)
        let love_w = clamp(
            profile.love_dilation * config.love_dilation.intensity,
            0.0,
            1.0,
        );
        if love_w > 0.001 && profile.heart_weight < 0.85 {
            let max_dil = clamp(config.love_dilation.max_size, 0.45, 0.89);
            let target_dil = lerp(
                raw_pupil,
                max_dil,
                love_w * (1.0 - profile.heart_weight * 0.7),
            );
            raw_pupil = raw_pupil.max(target_dil);
        }

        self.pupil_goal = exp_approach(self.pupil_goal, raw_pupil, dt, 0.08);
        let pupil_tau = (if self.pupil_goal < self.pupil {
            0.19
        } else {
            0.46
        }) * sm.sqrt();
        self.pupil = exp_approach(
            self.pupil,
            clamp(self.pupil_goal, 0.12, 0.89),
            dt,
            pupil_tau,
        );

        // Boot awakening
        let boot = smoother((t - self.boot_start - 0.06) / 0.72);
        if !self.booted && boot >= 1.0 {
            self.booted = true;
            self.behavior
                .look_at(t, 0.0, -0.01, self.yaw, self.pitch, 1.8, false);
        }
        let rem_flutter = self.sleep
            * if self.behavior.is_in_rem_burst(t) {
                (t * 14.0).sin().abs() * 0.03
            } else {
                0.0
            };
        let flinch_close = if self.flinch > 0.72 {
            (self.flinch - 0.72) * 1.1
        } else {
            0.0
        };
        self.lid = clamp(
            self.blink_lid * (1.0 - self.sleep) * boot - flinch_close + rem_flutter,
            0.0,
            1.0,
        );

        let trem = if config.micro_tremor {
            profile.tremor * 0.01 * (0.45 + 0.55 * org)
        } else {
            0.0
        };
        let tremor_x = if trem > 0.0002 {
            ((t * 47.3).sin() * 0.6 + (t * 79.1).sin() * 0.4) * trem
        } else {
            0.0
        };
        let tremor_y = if trem > 0.0002 {
            ((t * 53.7).cos() * 0.6 + (t * 89.3).sin() * 0.4) * trem
        } else {
            0.0
        };
        let bell = (1.0 - self.lid) * 0.08 * (1.0 - self.sleep);
        let breath = (self.breath_phase + (self.breath_phase * 0.17).sin() * 1.3).sin();

        let mut pose = EyePose {
            time: t,
            yaw: self.yaw + self.drift_x + self.micro_x + tremor_x * 1.35,
            pitch: self.pitch + self.drift_y + self.micro_y + tremor_y * 1.35 - bell,
            vel_yaw: self.vel_yaw,
            vel_pitch: self.vel_pitch,
            lid: self.lid,
            profile,
            pupil: self.pupil,
            moisture: clamp(self.moisture, 0.35, 1.5),
            tear_pool: self.tear_pool,
            tears: Vec::new(),
            exposure: 0.76 + config.light * 0.4,
            flinch: self.flinch,
            breath,
            pulse_phase: self.pulse_phase,
            tremor_x,
            tremor_y,
            intensity: self.emotions.intensity,
            // Restored third-eyelid state: resting lateral peek + active sweep
            // (original root: `clamp(max(profile.membraneRest, memSweep), 0, 1)`).
            third_lid: if config.show_membrane {
                clamp(self.mem_sweep.max(profile.membrane_rest), 0.0, 1.0)
            } else {
                0.0
            },
            third_lid_dir: self.mem_dir,
        };
        self.update_tears(dt, config, profile.tear_rate, &pose);
        pose.tear_pool = self.tear_pool;
        pose.tears = self.tears.clone();
        self.last_pose = Some(pose.clone());
        pose
    }
}
