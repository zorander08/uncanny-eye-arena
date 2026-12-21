//! Spring-driven ballistic saccades, fixational micro-movements, blink envelopes,
//! enhanced Love pupillary dilation, pupillary light reflex, breathing, and tear physics.

use core::f32::consts::TAU;

use crate::behavior::{BehaviorEngine, BlinkKind};
use crate::config::EyeConfig;
use crate::emotions::{desired_profile, EmotionEngine};
use crate::math::{clamp, exp_approach, lerp, smoother, Rng};
use crate::types::{EmotionId, EyePose, TearDrop};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlinkPhase {
    Idle,
    Closing,
    Hold,
    Opening,
}

#[derive(Clone, Debug)]
pub struct AnimationEngine {
    pub emotions: EmotionEngine,
    pub behavior: BehaviorEngine,

    pub time: f32,
    pub blink_count: u32,
    pub near_focus: f32,

    pub yaw: f32,
    pub pitch: f32,
    pub vel_yaw: f32,
    pub vel_pitch: f32,
    pub pupil: f32,
    pub lid: f32,
    pub tear_pool: f32,
    pub tears: Vec<TearDrop>,

    pupil_goal: f32,
    moisture: f32,
    flinch: f32,
    arousal: f32,
    sleep: f32,
    pulse_phase: f32,
    hippus_phase: f32,
    still: f32,
    breath_phase: f32,
    tear_cooldown: f32,

    blink_phase: BlinkPhase,
    blink_t: f32,
    blink_closing: f32,
    blink_hold: f32,
    blink_opening: f32,
    blink_depth: f32,
    blink_lid: f32,
    blink_kind: BlinkKind,
    blink_ready_at: f32,
    reflex_ready_at: f32,
    queued_blinks: u8,
    queued_slow: f32,
    queued_depth: f32,
    queued_kind: BlinkKind,

    drift_x: f32,
    drift_y: f32,
    drift_goal_x: f32,
    drift_goal_y: f32,
    next_drift: f32,
    micro_x: f32,
    micro_y: f32,
    micro_goal_x: f32,
    micro_goal_y: f32,
    next_micro: f32,

    boot_start: f32,
    booted: bool,
}

impl Default for AnimationEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationEngine {
    pub fn new() -> Self {
        Self {
            emotions: EmotionEngine::new(),
            behavior: BehaviorEngine::new(),
            time: 0.0,
            blink_count: 0,
            near_focus: 0.0,
            yaw: 0.04,
            pitch: 0.08,
            vel_yaw: 0.0,
            vel_pitch: 0.0,
            pupil: 0.42,
            lid: 0.0,
            tear_pool: 0.0,
            tears: Vec::with_capacity(4),
            pupil_goal: 0.39,
            moisture: 0.88,
            flinch: 0.0,
            arousal: 0.0,
            sleep: 0.0,
            pulse_phase: 0.0,
            hippus_phase: 0.0,
            still: 0.0,
            breath_phase: 0.0,
            tear_cooldown: 0.0,
            blink_phase: BlinkPhase::Idle,
            blink_t: 0.0,
            blink_closing: 0.085,
            blink_hold: 0.035,
            blink_opening: 0.21,
            blink_depth: 1.0,
            blink_lid: 1.0,
            blink_kind: BlinkKind::Spontaneous,
            blink_ready_at: 0.0,
            reflex_ready_at: 0.0,
            queued_blinks: 0,
            queued_slow: 1.0,
            queued_depth: 1.0,
            queued_kind: BlinkKind::Emotional,
            drift_x: 0.0,
            drift_y: 0.0,
            drift_goal_x: 0.0,
            drift_goal_y: 0.0,
            next_drift: 0.0,
            micro_x: 0.0,
            micro_y: 0.0,
            micro_goal_x: 0.0,
            micro_goal_y: 0.0,
            next_micro: 0.45,
            boot_start: 0.0,
            booted: false,
        }
    }
    pub(crate) fn sync_expression(&mut self, pose: &EyePose) {
        self.pupil = pose.pupil;
        self.pupil_goal = pose.pupil;
        self.sleep = 1.0 - pose.lid;
        self.lid = pose.lid;
    }

    pub fn interrupt_expression(&mut self) {
        self.blink_phase = BlinkPhase::Idle;
        self.blink_t = 0.0;
        self.blink_lid = 1.0;
        self.queued_blinks = 0;
        self.blink_ready_at = self.time;
        self.reflex_ready_at = self.time;
        self.sleep = 0.0;
        self.flinch = 0.0;
        self.arousal = 0.0;
        self.tears.clear();
        self.tear_pool = 0.0;
    }

    pub fn reboot(&mut self) {
        self.boot_start = self.time;
        self.booted = false;
        self.sleep = 0.0;
        self.behavior.activity = "пробуждается";
    }

    pub fn skip_boot(&mut self) {
        self.booted = true;
        self.boot_start = self.time - 2.0;
        self.lid = 1.0;
        self.yaw = 0.0;
        self.pitch = 0.0;
    }

    pub fn blink(&mut self, depth: f32, slow: f32, rng: &mut Rng) {
        if self.blink_phase != BlinkPhase::Idle {
            self.queued_blinks = (self.queued_blinks + 1).min(2);
            self.queued_slow = slow;
            self.queued_depth = clamp(depth, 0.0, 1.0);
            self.queued_kind = BlinkKind::Emotional;
            return;
        }
        self.start_blink(BlinkKind::Emotional, depth, slow, rng);
    }

    pub fn active_blink_kind(&self) -> Option<BlinkKind> {
        (self.blink_phase != BlinkPhase::Idle).then_some(self.blink_kind)
    }

    pub fn reflex_blink(&mut self, depth: f32, rng: &mut Rng) {
        if self.time < self.reflex_ready_at || self.blink_phase != BlinkPhase::Idle {
            return;
        }
        self.reflex_ready_at = self.time + 0.75;
        self.start_blink(BlinkKind::Reflex, depth, 0.72, rng);
    }

    fn start_blink(&mut self, kind: BlinkKind, depth: f32, slow: f32, rng: &mut Rng) {
        self.blink_kind = kind;
        let s = clamp(slow, 0.2, 4.0)
            * if kind == BlinkKind::Reflex {
                1.0
            } else {
                self.emotions.current.blink_slow
            }
            * rng.range(0.84, 1.20);
        self.blink_phase = BlinkPhase::Closing;
        self.blink_t = 0.0;
        self.blink_depth = clamp(depth, 0.0, 1.0);
        self.blink_closing =
            rng.range(0.06, 0.10) * s.sqrt() * if kind == BlinkKind::Reflex { 0.7 } else { 1.0 };
        let extra = if kind != BlinkKind::Reflex
            && self.emotions.target == EmotionId::Sleepy
            && rng.next_f32() < 0.34
        {
            rng.range(0.24, 0.92)
        } else {
            0.0
        };
        self.blink_hold = rng.range(0.014, 0.06) * s + extra;
        self.blink_opening = rng.range(0.14, 0.26) * s;
        self.blink_count += 1;
        self.behavior.on_blink(self.time, kind);
    }

    pub fn double_blink(&mut self, rng: &mut Rng) {
        self.blink(1.0, 0.85, rng);
        self.queued_blinks = self.queued_blinks.max(1);
        self.queued_slow = 0.85;
        self.queued_depth = 1.0;
        self.queued_kind = BlinkKind::Emotional;
    }

    pub fn flinch_stimulus(&mut self, amount: f32, arousal_boost: f32) {
        self.flinch = clamp(self.flinch.max(amount), 0.0, 1.0);
        self.arousal = clamp(self.arousal + arousal_boost, 0.0, 1.0);
    }

    pub fn dilate(&mut self, amount: f32) {
        self.arousal = clamp(self.arousal + amount, 0.0, 1.0);
    }

    pub fn spawn_tear(&mut self, rng: &mut Rng) {
        if self.tears.len() >= 4 {
            return;
        }
        self.tears.push(TearDrop {
            t: rng.range(0.22, 0.44),
            x: 0.0,
            y_offset: 0.008,
            vy: 0.0,
            radius: rng.range(0.036, 0.052),
            swell: 0.0,
            alpha: 0.96,
            seed: rng.range(0.0, TAU),
        });
        self.tear_pool = (self.tear_pool - rng.range(0.42, 0.58)).max(0.24);
        self.tear_cooldown = rng.range(2.2, 4.6);
    }

    fn update_tears(&mut self, dt: f32, tear_rate: f32, did_blink_peak: bool, rng: &mut Rng) {
        if self.tear_cooldown > 0.0 {
            self.tear_cooldown = (self.tear_cooldown - dt).max(0.0);
        }
        if tear_rate > 0.08 {
            self.tear_pool = clamp(self.tear_pool + dt * 0.22 * tear_rate, 0.0, 1.0);
            if self.tear_cooldown <= 0.0
                && (self.tear_pool >= 0.90 || (did_blink_peak && self.tear_pool >= 0.48))
            {
                self.spawn_tear(rng);
            }
        } else {
            self.tear_pool = exp_approach(self.tear_pool, 0.0, dt, 2.8);
        }

        let mut i = self.tears.len();
        while i > 0 {
            i -= 1;
            let td = &mut self.tears[i];
            if td.swell < 1.0 {
                td.swell = (td.swell + dt * 1.15).min(1.0);
                td.y_offset = td.swell * 0.032;
            } else {
                td.vy = (td.vy + dt * 0.34).min(0.42);
                td.y_offset += td.vy * dt;
                td.x += (self.time * 1.9 + td.seed + td.y_offset * 7.5).sin() * 0.018 * dt;
                if td.y_offset > 0.34 {
                    td.alpha = (1.0 - (td.y_offset - 0.34) / 0.36).max(0.0);
                }
            }
            if td.alpha <= 0.01 || td.y_offset > 0.78 {
                self.tears.remove(i);
            }
        }
    }

    pub fn step(&mut self, dt_raw: f32, config: &EyeConfig, rng: &mut Rng) -> (EyePose, bool) {
        self.step_reusing(dt_raw, config, rng, Vec::new())
    }

    pub(crate) fn step_reusing(
        &mut self,
        dt_raw: f32,
        config: &EyeConfig,
        rng: &mut Rng,
        mut tears: Vec<TearDrop>,
    ) -> (EyePose, bool) {
        let dt = clamp(dt_raw, 0.001, 0.05) * clamp(config.speed, 0.15, 3.0);
        self.time += dt;
        let t = self.time;
        if self.blink_phase == BlinkPhase::Idle
            && self.queued_blinks > 0
            && t >= self.blink_ready_at
        {
            self.queued_blinks -= 1;
            self.start_blink(self.queued_kind, self.queued_depth, self.queued_slow, rng);
        }

        let m = config.motion;
        self.emotions.motion = m;
        let decayed =
            self.emotions
                .update(dt, config.auto_return, config.organicity, config.smoothness);
        let mut profile = self.emotions.current;
        self.still = exp_approach(
            self.still,
            (self.emotions.freeze_remaining * 6.0 * m.freeze).min(1.0),
            dt,
            0.08,
        );
        let life = m.life * 1.25 * m.scale * (1.0 - 0.86 * self.still);
        profile.restlessness *= m.frequency * (0.3 + 0.7 * m.restless) * (0.35 + 0.65 * life);
        self.hippus_phase += dt * m.hippusRate;

        let is_dream = self.emotions.target == EmotionId::Dream;
        self.sleep = exp_approach(
            self.sleep,
            if is_dream {
                0.12 * self.emotions.expressed_intensity
            } else {
                0.0
            },
            dt,
            if is_dream { 0.72 } else { 0.36 },
        );
        self.flinch = exp_approach(self.flinch, 0.0, dt, 0.30);
        self.arousal = exp_approach(self.arousal, 0.0, dt, 2.8);
        self.moisture = exp_approach(self.moisture, profile.moisture * 0.8, dt, 3.6);

        self.pulse_phase += dt * profile.iris_pulse_freq;
        self.breath_phase += dt
            * m.breathRate
            * if is_dream {
                0.42
            } else {
                lerp(0.55, 1.22, clamp(profile.hood_tension, 0.0, 1.0))
            };

        let is_frozen = self.still > 0.6;
        self.behavior.micro_restless = config.micro_restless;
        let decision = self.behavior.update(
            t,
            dt,
            self.yaw,
            self.pitch,
            config.behavior,
            config.autonomous,
            self.emotions.target,
            &profile,
            config.blink_rate * m.autoBlink * life,
            config.organicity,
            is_frozen,
            self.blink_phase == BlinkPhase::Idle
                && t >= self.blink_ready_at
                && self.queued_blinks == 0,
            self.sleep,
            rng,
        );

        if let Some(tb) = decision.trigger_blink {
            if m.autoBlink > 0.0 && life > 0.0 && m.blinkDepth > 0.0 {
                self.start_blink(tb.kind, tb.depth * m.blinkDepth, tb.slow, rng);
                if tb.depth >= 0.95 && rng.next_f32() < m.double {
                    self.queued_blinks = 1;
                    self.queued_slow = 0.88;
                    self.queued_depth = tb.depth * m.blinkDepth;
                    self.queued_kind = tb.kind;
                }
            }
        }

        // Ballistic saccade spring
        let sm_inv = 1.0 / clamp(config.smoothness, 0.45, 2.2);
        let base_stiff = if config.behavior == crate::types::BehaviorModeId::Reading || is_dream {
            840.0
        } else {
            480.0
        } * sm_inv;
        let distance = crate::math::h2(
            decision.target_yaw - self.yaw,
            decision.target_pitch - self.pitch,
        );
        let k = base_stiff * clamp(profile.saccade_speed, 0.25, 2.8) * m.gazeK / 480.0
            * m.saccadeSpeed
            / m.gazeM
            / (1.0 + distance * 0.45);
        let damping = (m.gazeD / 40.0 / m.gazeM.sqrt()).max(0.62)
            * 2.0
            * k.sqrt()
            * if profile.saccade_speed > 1.7 {
                0.86
            } else {
                0.94
            };
        let directed = self.behavior.directed();
        let amp = if directed {
            1.0
        } else {
            (m.amplitude * life).min(1.5)
        };
        let ready = if self.emotions.elapsed >= m.gaze * m.stagger * 0.001 || directed {
            1.0
        } else {
            0.0
        };
        let substeps = ((dt / 0.0015).ceil() as usize).max(1);
        let h = dt / substeps as f32;
        for _ in 0..substeps {
            self.vel_yaw +=
                (k * ready * (decision.target_yaw * amp - self.yaw) - damping * self.vel_yaw) * h;
            self.vel_pitch += (k * ready * (decision.target_pitch * amp - self.pitch)
                - damping * self.vel_pitch)
                * h;
            self.yaw += self.vel_yaw * h;
            self.pitch += self.vel_pitch * h;
        }

        // Fixational drift & microsaccades
        let org = config.organicity;
        let jit = (0.01 * org + profile.gaze_jitter * 0.03) * life * m.restless;
        if t >= self.next_drift {
            self.drift_goal_x = clamp(self.drift_goal_x + rng.gauss() * jit * 0.4, -jit, jit);
            self.drift_goal_y = clamp(
                self.drift_goal_y + rng.gauss() * jit * 0.3,
                -jit * 0.78,
                jit * 0.78,
            );
            self.next_drift = t + rng.range(0.10, 0.24);
        }
        let gaze_speed = crate::math::h2(self.vel_yaw, self.vel_pitch);
        let fixation = clamp(1.0 - gaze_speed / 0.8, 0.0, 1.0);
        self.drift_x = exp_approach(self.drift_x, self.drift_goal_x * fixation, dt, 0.35);
        self.drift_y = exp_approach(self.drift_y, self.drift_goal_y * fixation, dt, 0.35);
        if decision.did_saccade || gaze_speed > 0.8 {
            self.next_micro = self.next_micro.max(t + 0.18);
        } else if t >= self.next_micro {
            self.micro_goal_x = -self.drift_x * 0.65 + rng.gauss() * jit * 0.55;
            self.micro_goal_y = -self.drift_y * 0.65 + rng.gauss() * jit * 0.4;
            self.next_micro = t + rng.range(0.35, 1.65) / (0.6 + profile.gaze_jitter * 1.4);
        }
        self.micro_x = exp_approach(self.micro_x, self.micro_goal_x * fixation, dt, 0.025);
        self.micro_y = exp_approach(self.micro_y, self.micro_goal_y * fixation, dt, 0.025);
        self.micro_goal_x = exp_approach(self.micro_goal_x, 0.0, dt, 0.42);
        self.micro_goal_y = exp_approach(self.micro_goal_y, 0.0, dt, 0.42);

        // Blink envelope
        let mut did_blink_peak = false;
        match self.blink_phase {
            BlinkPhase::Idle => {}
            BlinkPhase::Closing => {
                self.blink_t += dt;
                let p = clamp(self.blink_t / self.blink_closing, 0.0, 1.0);
                self.blink_lid = 1.0 - self.blink_depth * smoother(p.powf(0.78));
                if p >= 1.0 {
                    self.blink_phase = BlinkPhase::Hold;
                    self.blink_t = 0.0;
                    did_blink_peak = true;
                    self.moisture = self.moisture.max(profile.moisture * 1.12);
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
                    self.blink_ready_at = t + if self.queued_blinks > 0 { 0.10 } else { 0.30 };
                }
            }
        }

        self.update_tears(dt, profile.tear_rate, did_blink_peak, rng);

        // Pupillary light reflex + hippus + dramatic Love/Affection dilation (up to `love_dilation_max`)
        let phase = self.hippus_phase;
        let hippus = (phase * 1.85 + (phase * 0.47).sin() * 2.1).sin()
            * (0.007 + profile.tremor * 0.016)
            + (phase * 0.33).sin() * 0.006;
        let light_shift = lerp(0.11, -0.09, clamp(config.light, 0.0, 1.0).powf(0.8));
        let base_pupil =
            (profile.pupil_size + light_shift + self.arousal * 0.06 + self.flinch * 0.04
                - self.near_focus * 0.035
                + hippus * m.hippus * life)
                * clamp(config.pupil_scale, 0.40, 2.0);

        let love_w = clamp(
            profile.love_weight * config.love_dilation_strength,
            0.0,
            1.0,
        );
        let max_love = clamp(config.love_dilation_max, 0.58, 0.94);
        let target_pupil = if love_w > 0.005 {
            clamp(lerp(base_pupil, max_love, love_w), 0.14, max_love)
        } else {
            clamp(base_pupil, 0.14, 0.74)
        };
        let upper_cap = lerp(0.74, max_love, love_w);
        self.pupil_goal = exp_approach(self.pupil_goal, target_pupil, dt, 0.09);
        let pupil_tau = if self.pupil_goal < self.pupil {
            0.18
        } else {
            0.32
        };
        self.pupil = exp_approach(
            self.pupil,
            clamp(self.pupil_goal, 0.14, upper_cap),
            dt,
            pupil_tau,
        );

        // Boot awakening
        let boot = smoother((t - self.boot_start - 0.12) / 0.82);
        if !self.booted && boot >= 1.0 {
            self.booted = true;
            self.behavior.look_at(
                t,
                0.0,
                -0.01,
                self.yaw,
                self.pitch,
                1.6,
                "сфокусировался на вас",
                false,
                rng,
            );
        }
        let rem_flutter = self.sleep
            * if self.behavior.is_in_rem_burst(t) {
                (t * 14.0).sin().abs() * 0.035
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

        let org_scale = 0.45 + 0.55 * clamp(org, 0.0, 1.0);
        let trem = if config.micro_tremor {
            profile.tremor * 0.01 * org_scale * m.tremor * life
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
        let breath =
            m.breath * life * (self.breath_phase + (self.breath_phase * 0.17).sin() * 1.3).sin();

        tears.clone_from(&self.tears);
        let lid_follow = -self.pitch * 0.035 * life;
        profile.aperture_open += breath * 0.012 + lid_follow;
        profile.brow_lift += breath * 0.006 + lid_follow * 0.3 - (1.0 - self.blink_lid) * 0.008;
        profile.lower_lift += breath * 0.002;
        let pose = EyePose {
            time: t,
            yaw: self.yaw + self.drift_x + self.micro_x + tremor_x * 1.4,
            pitch: self.pitch + self.drift_y + self.micro_y + tremor_y * 1.4 - bell,
            vel_yaw: self.vel_yaw,
            vel_pitch: self.vel_pitch,
            lid: self.lid,
            profile,
            pupil: self.pupil,
            moisture: clamp(self.moisture, 0.35, 1.45),
            tear_pool: self.tear_pool,
            tears,
            exposure: (0.76 + config.light * 0.38) * clamp(config.brightness, 0.45, 1.65),
            flinch: self.flinch,
            breath,
            pulse_phase: self.pulse_phase,
            tremor_x,
            tremor_y,
            intensity: self.emotions.expressed_intensity,
        };
        (pose, decayed)
    }
}

/// Builds a crisp deterministic static pose (used for thumbnail previews & `--once` CLI).
pub fn build_static_pose(config: &EyeConfig, time: f32) -> EyePose {
    let profile = desired_profile(config.emotion, config.intensity, None, 0.0);
    let light_shift = lerp(0.11, -0.09, clamp(config.light, 0.0, 1.0).powf(0.8));
    let base_pupil = (profile.pupil_size + light_shift) * clamp(config.pupil_scale, 0.40, 2.0);
    let love_w = clamp(
        profile.love_weight * config.love_dilation_strength,
        0.0,
        1.0,
    );
    let max_love = clamp(config.love_dilation_max, 0.58, 0.94);
    let pupil = if love_w > 0.005 {
        clamp(lerp(base_pupil, max_love, love_w), 0.14, max_love)
    } else {
        clamp(base_pupil, 0.14, 0.74)
    };
    let tears = if config.emotion == EmotionId::Sadness {
        vec![TearDrop {
            t: 0.34,
            x: 0.01,
            y_offset: 0.11,
            vy: 0.12,
            radius: 0.044,
            swell: 1.0,
            alpha: 0.94,
            seed: 1.2,
        }]
    } else {
        Vec::new()
    };
    EyePose {
        time,
        yaw: config.intensity
            * match config.emotion {
                EmotionId::Suspicion => -0.34,
                EmotionId::Curiosity => 0.21,
                EmotionId::Disgust => 0.29,
                EmotionId::Dream => -0.18,
                EmotionId::Fear => -0.12,
                _ => 0.0,
            },
        pitch: profile.gaze_bias_y * 0.74,
        vel_yaw: 0.0,
        vel_pitch: 0.0,
        lid: if config.emotion == EmotionId::Dream {
            1.0 - 0.12 * config.intensity
        } else {
            1.0
        },
        profile,
        pupil,
        moisture: clamp(profile.moisture * 0.9, 0.35, 1.45),
        tear_pool: if config.emotion == EmotionId::Sadness {
            0.78
        } else {
            0.0
        },
        tears,
        exposure: (0.76 + config.light * 0.38) * clamp(config.brightness, 0.45, 1.65),
        flinch: 0.0,
        breath: 0.0,
        pulse_phase: time * profile.iris_pulse_freq,
        tremor_x: 0.0,
        tremor_y: 0.0,
        intensity: config.intensity,
    }
}
