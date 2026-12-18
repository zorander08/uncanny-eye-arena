//! Deterministic autonomous gaze, blink, reading, scanning, and REM behavior engine.

use crate::math::{clamp, exp_approach, h2, Rng};
use crate::types::{BehaviorModeId, EmotionId, EmotionProfile};

#[derive(Clone, Copy, Debug)]
pub struct BehaviorDecision {
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub trigger_blink: Option<(f32, f32)>,
    /// Translucent nictitating membrane sweep: `(strength, speed, dir)` —
    /// restored from the original Interactive Terminal Eye.
    pub trigger_membrane: Option<(f32, f32, f32)>,
    pub did_saccade: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ActivityCode {
    Waking = 0,
    FollowingCursor = 1,
    CalmlyObserving = 2,
    Autonomous = 3,
    Staring = 4,
    Reading = 5,
    Scanning = 6,
    ManualHold = 7,
    FrozenShock = 8,
    IntenseRage = 9,
    LockingTarget = 10,
    LookingAway = 11,
    WarmGaze = 12,
    AdoringGaze = 13,
    QuietDowncast = 14,
    AnxiousDarting = 15,
    Focused = 16,
    Dreaming = 17,
    Drowsy = 18,
    LookingAround = 19,
}

pub struct BehaviorEngine {
    pub activity: ActivityCode,
    pub saccade_count: u32,
    rng: Rng,

    target_yaw: f32,
    target_pitch: f32,

    cursor_yaw: f32,
    cursor_pitch: f32,
    cursor_moved_at: f32,
    cursor_seen: bool,

    manual_yaw: f32,
    manual_pitch: f32,
    manual_until: f32,
    manual_pinned: bool,

    typing_until: f32,
    typing_x: f32,

    next_fixation: f32,
    next_blink: f32,
    pending_blink_at: f32,
    next_membrane: f32,
    /// Micro-behavior flag mirror of `config.micro_restless`, synced each update.
    pub micro_restless: bool,

    reading_pos: u32,
    reading_steps: u32,
    reading_line: u32,
    reading_next: f32,

    scan_dir: f32,
    scan_x: f32,
    scan_y: f32,
    scan_next: f32,

    rem_burst_until: f32,
    rem_next_burst: f32,
    rem_next_move: f32,
}

impl BehaviorEngine {
    pub fn new(seed: u32) -> Self {
        Self {
            activity: ActivityCode::Waking,
            saccade_count: 0,
            rng: Rng::new(seed ^ 0xA5A5_1337),
            target_yaw: 0.04,
            target_pitch: 0.02,
            cursor_yaw: 0.0,
            cursor_pitch: 0.0,
            cursor_moved_at: -20.0,
            cursor_seen: false,
            manual_yaw: 0.0,
            manual_pitch: 0.0,
            manual_until: 0.0,
            manual_pinned: false,
            typing_until: 0.0,
            typing_x: -0.2,
            next_fixation: 1.1,
            next_blink: 2.6,
            pending_blink_at: -1.0,
            next_membrane: 4.5,
            micro_restless: true,
            reading_pos: 0,
            reading_steps: 7,
            reading_line: 0,
            reading_next: 0.0,
            scan_dir: 1.0,
            scan_x: -0.55,
            scan_y: 0.0,
            scan_next: 0.0,
            rem_burst_until: 0.0,
            rem_next_burst: 2.8,
            rem_next_move: 0.0,
        }
    }

    pub fn reseed(&mut self, seed: u32) {
        self.rng = Rng::new(seed ^ 0xA5A5_1337);
    }

    pub fn notice_cursor(&mut self, time: f32, yaw: f32, pitch: f32, mode: BehaviorModeId) {
        let moved = h2(yaw - self.cursor_yaw, pitch - self.cursor_pitch);
        self.cursor_yaw = clamp(yaw, -0.70, 0.70);
        self.cursor_pitch = clamp(pitch, -0.44, 0.44);
        self.cursor_seen = true;
        if moved > 0.012 {
            self.cursor_moved_at = time;
        }
        if moved > 0.58 && mode == BehaviorModeId::Follow && self.rng.next_f32() < 0.4 {
            self.pending_blink_at = time + self.rng.range(0.08, 0.22);
        }
    }

    pub fn notice_typing(&mut self, time: f32, char_count: usize) {
        self.typing_until = time + 1.25;
        self.typing_x = clamp(-0.34 + char_count as f32 * 0.013, -0.34, 0.32);
    }

    pub fn look_at(
        &mut self,
        time: f32,
        yaw: f32,
        pitch: f32,
        cur_yaw: f32,
        cur_pitch: f32,
        duration: f32,
        pin: bool,
    ) {
        self.manual_yaw = clamp(yaw, -0.72, 0.72);
        self.manual_pitch = clamp(pitch, -0.46, 0.46);
        self.manual_pinned = pin;
        self.manual_until = if pin { f32::INFINITY } else { time + duration };
        self.activity = ActivityCode::ManualHold;
        self.saccade_count += 1;
        if h2(self.manual_yaw - cur_yaw, self.manual_pitch - cur_pitch) > 0.44
            && self.rng.next_f32() < 0.5
        {
            self.pending_blink_at = time + self.rng.range(0.10, 0.28);
        }
    }

    pub fn clear_manual(&mut self) {
        self.manual_pinned = false;
        self.manual_until = 0.0;
    }

    pub fn on_mode_change(&mut self, time: f32, mode: BehaviorModeId) {
        self.next_fixation = time;
        if mode != BehaviorModeId::Manual {
            self.manual_pinned = false;
        }
        self.activity = match mode {
            BehaviorModeId::Reading => {
                self.reading_pos = 0;
                self.reading_line = 0;
                self.reading_steps = 7;
                self.reading_next = time + 0.2;
                ActivityCode::Reading
            }
            BehaviorModeId::Scan => {
                self.scan_dir = 1.0;
                self.scan_x = -0.58;
                self.scan_y = -0.06;
                self.scan_next = time + 0.15;
                ActivityCode::Scanning
            }
            BehaviorModeId::Stare => ActivityCode::Staring,
            BehaviorModeId::Auto => ActivityCode::Autonomous,
            BehaviorModeId::Manual => {
                self.manual_pinned = true;
                ActivityCode::ManualHold
            }
            BehaviorModeId::Follow => {
                if self.cursor_seen {
                    ActivityCode::FollowingCursor
                } else {
                    ActivityCode::CalmlyObserving
                }
            }
        };
    }

    pub fn on_emotion_change(
        &mut self,
        time: f32,
        emotion: EmotionId,
        cur_yaw: f32,
        cur_pitch: f32,
    ) {
        if self.manual_pinned {
            return;
        }
        match emotion {
            EmotionId::Dream => {
                self.rem_next_burst = time + self.rng.range(2.2, 4.6);
                self.activity = ActivityCode::Dreaming;
            }
            EmotionId::Shock => {
                let (cy, cp) = if self.cursor_seen {
                    (self.cursor_yaw * 0.4, self.cursor_pitch * 0.4)
                } else {
                    (0.0, -0.02)
                };
                self.look_at(time, cy, cp, cur_yaw, cur_pitch, 1.4, false);
                self.activity = ActivityCode::FrozenShock;
            }
            EmotionId::Rage => {
                let cy = if self.cursor_seen {
                    self.cursor_yaw * 0.55
                } else {
                    0.0
                };
                self.look_at(time, cy, -0.02, cur_yaw, cur_pitch, 2.2, false);
                self.activity = ActivityCode::IntenseRage;
            }
            EmotionId::Hunt => {
                let cy = if self.cursor_seen {
                    self.cursor_yaw * 0.55
                } else {
                    0.0
                };
                self.look_at(time, cy, -0.02, cur_yaw, cur_pitch, 2.2, false);
                self.activity = ActivityCode::LockingTarget;
            }
            EmotionId::Disgust => {
                let side = if self.cursor_yaw >= 0.0 { -1.0 } else { 1.0 };
                let away = side * self.rng.range(0.32, 0.52);
                self.look_at(time, away, 0.06, cur_yaw, cur_pitch, 1.8, false);
                self.activity = ActivityCode::LookingAway;
            }
            EmotionId::Love => {
                let cy = if self.cursor_seen {
                    self.cursor_yaw * 0.3
                } else {
                    0.0
                };
                self.look_at(time, cy, 0.0, cur_yaw, cur_pitch, 2.6, false);
                self.activity = ActivityCode::WarmGaze;
            }
            EmotionId::StronglyInLove => {
                let cy = if self.cursor_seen {
                    self.cursor_yaw * 0.25
                } else {
                    0.0
                };
                self.look_at(time, cy, -0.01, cur_yaw, cur_pitch, 3.0, false);
                self.activity = ActivityCode::AdoringGaze;
            }
            EmotionId::Sadness => {
                let y = self.rng.range(-0.22, -0.06);
                let p = self.rng.range(0.20, 0.30);
                self.look_at(time, y, p, cur_yaw, cur_pitch, 3.6, false);
                self.activity = ActivityCode::QuietDowncast;
            }
            EmotionId::Fear => {
                self.manual_until = 0.0;
                self.next_fixation = time + 0.14;
                self.activity = ActivityCode::AnxiousDarting;
            }
            EmotionId::Focus => {
                self.look_at(time, 0.0, 0.0, cur_yaw, cur_pitch, 2.4, false);
                self.activity = ActivityCode::Focused;
            }
            _ => {}
        }
        let next = time + self.rng.range(1.6, 5.0);
        self.next_blink = self.next_blink.min(next);
    }

    pub fn is_in_rem_burst(&self, time: f32) -> bool {
        time < self.rem_burst_until
    }

    fn schedule_next_blink(
        &mut self,
        time: f32,
        profile: &EmotionProfile,
        blink_rate: f32,
        organicity: f32,
    ) {
        if blink_rate <= 0.01 {
            self.next_blink = time + 999.0;
            return;
        }
        let rate = blink_rate.max(0.08);
        let skew = 1.15 + clamp(organicity, 0.0, 1.0) * 0.8;
        let span = (profile.blink_min
            + (profile.blink_max - profile.blink_min) * self.rng.next_f32().powf(skew))
            / rate;
        self.next_blink = time + clamp(span, 0.45, 42.0);
    }

    /// Spontaneous translucent membrane sweeps — restored from the original
    /// Interactive Terminal Eye (`scheduleNextMembrane`).
    fn schedule_next_membrane(&mut self, time: f32, profile: &EmotionProfile, organicity: f32) {
        let rate = (profile.membrane_rate * (0.4 + clamp(organicity, 0.0, 1.4) * 0.9)).max(0.05);
        self.next_membrane = time + (4.2 + self.rng.next_f32().powf(1.5) * 14.0) / rate;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        time: f32,
        dt: f32,
        cur_yaw: f32,
        cur_pitch: f32,
        mode: BehaviorModeId,
        emotion: EmotionId,
        profile: &EmotionProfile,
        blink_rate: f32,
        organicity: f32,
        is_frozen: bool,
        blink_idle: bool,
        sleep: f32,
    ) -> BehaviorDecision {
        let mut did_saccade = false;
        let mut trigger_blink = None;
        let mut trigger_membrane = None;

        if sleep > 0.72 {
            if time >= self.rem_next_burst {
                self.rem_burst_until = time + self.rng.range(1.2, 2.8);
                self.rem_next_burst = time + self.rng.range(4.5, 9.5);
            }
            if time < self.rem_burst_until && time >= self.rem_next_move {
                self.target_yaw = self.rng.range(-0.56, 0.56);
                self.target_pitch = self.rng.range(-0.28, 0.14);
                self.rem_next_move = time + self.rng.range(0.14, 0.36);
                did_saccade = true;
            }
            self.activity = ActivityCode::Dreaming;
        } else if !is_frozen {
            if mode == BehaviorModeId::Manual || self.manual_pinned || time < self.manual_until {
                self.target_yaw = self.manual_yaw;
                self.target_pitch = self.manual_pitch;
            } else if time < self.typing_until {
                self.target_yaw = exp_approach(self.target_yaw, self.typing_x, dt, 0.08);
                self.target_pitch = exp_approach(self.target_pitch, 0.24, dt, 0.12);
                self.activity = ActivityCode::Reading;
            } else {
                match mode {
                    BehaviorModeId::Follow => {
                        let cursor_fresh = self.cursor_seen && (time - self.cursor_moved_at) < 3.6;
                        if cursor_fresh {
                            let tau =
                                if matches!(emotion, EmotionId::Love | EmotionId::StronglyInLove) {
                                    0.22
                                } else {
                                    0.06
                                };
                            self.target_yaw =
                                exp_approach(self.target_yaw, self.cursor_yaw, dt, tau);
                            self.target_pitch =
                                exp_approach(self.target_pitch, self.cursor_pitch, dt, tau);
                            self.activity = ActivityCode::FollowingCursor;
                        } else if time >= self.next_fixation {
                            self.pick_autonomous(
                                time, cur_yaw, cur_pitch, emotion, profile, organicity,
                            );
                            did_saccade = true;
                        }
                    }
                    BehaviorModeId::Auto => {
                        if time >= self.next_fixation {
                            self.pick_autonomous(
                                time, cur_yaw, cur_pitch, emotion, profile, organicity,
                            );
                            did_saccade = true;
                        }
                    }
                    BehaviorModeId::Stare => {
                        self.target_yaw = exp_approach(self.target_yaw, 0.0, dt, 0.18);
                        self.target_pitch = exp_approach(self.target_pitch, 0.0, dt, 0.18);
                        self.activity = ActivityCode::Staring;
                    }
                    BehaviorModeId::Reading => {
                        if time >= self.reading_next {
                            self.reading_pos += 1;
                            if self.reading_pos >= self.reading_steps {
                                self.reading_pos = 0;
                                self.reading_line = (self.reading_line + 1) % 4;
                                self.reading_steps =
                                    (5.0 + self.rng.next_f32() * 5.0).round() as u32;
                                self.target_yaw = -0.52;
                                self.target_pitch = -0.18 + self.reading_line as f32 * 0.11;
                                self.reading_next = time + self.rng.range(0.28, 0.45);
                            } else {
                                let u = self.reading_pos as f32 / self.reading_steps as f32;
                                self.target_yaw = -0.52 + u * 1.04 + self.rng.gauss() * 0.03;
                                self.target_pitch = -0.18
                                    + self.reading_line as f32 * 0.11
                                    + self.rng.gauss() * 0.015;
                                self.reading_next = time + self.rng.range(0.18, 0.34);
                            }
                            self.saccade_count += 1;
                            did_saccade = true;
                        }
                        self.activity = ActivityCode::Reading;
                    }
                    BehaviorModeId::Scan => {
                        if time >= self.scan_next {
                            self.scan_x += self.scan_dir * 0.24;
                            if self.scan_x > 0.62 || self.scan_x < -0.62 {
                                self.scan_dir = -self.scan_dir;
                                self.scan_x = clamp(self.scan_x, -0.62, 0.62);
                                self.scan_y =
                                    clamp(self.scan_y + self.rng.range(-0.14, 0.14), -0.24, 0.24);
                            }
                            self.target_yaw = self.scan_x;
                            self.target_pitch = self.scan_y;
                            self.scan_next = time + 0.42;
                            self.saccade_count += 1;
                            did_saccade = true;
                        }
                        self.activity = ActivityCode::Scanning;
                    }
                    BehaviorModeId::Manual => {}
                }
            }
        }

        if sleep < 0.35 && blink_idle && blink_rate > 0.01 {
            if self.pending_blink_at > 0.0 && time >= self.pending_blink_at {
                self.pending_blink_at = -1.0;
                trigger_blink = Some((1.0, 0.92));
                self.schedule_next_blink(time, profile, blink_rate, organicity);
            } else if time >= self.next_blink {
                let partial = if self.rng.next_f32() < 0.14 * organicity {
                    self.rng.range(0.45, 0.78)
                } else {
                    1.0
                };
                trigger_blink = Some((partial, 1.0));
                self.schedule_next_blink(time, profile, blink_rate, organicity);
            }
        }

        // Spontaneous translucent nictitating membrane sweeps — restored from the
        // original Interactive Terminal Eye.
        if sleep < 0.45 && !is_frozen && time >= self.next_membrane {
            let strength = if self.rng.next_f32() < 0.4 {
                self.rng.range(0.38, 0.68)
            } else {
                self.rng.range(0.78, 1.0)
            };
            let dir = if self.rng.next_f32() < 0.76 { -1.0 } else { 1.0 };
            let speed = self.rng.range(0.8, 1.4);
            trigger_membrane = Some((strength, speed, dir));
            self.schedule_next_membrane(time, profile, organicity);
        }

        BehaviorDecision {
            target_yaw: clamp(self.target_yaw, -0.72, 0.72),
            target_pitch: clamp(self.target_pitch, -0.46, 0.46),
            trigger_blink,
            trigger_membrane,
            did_saccade,
        }
    }

    fn pick_autonomous(
        &mut self,
        time: f32,
        cur_yaw: f32,
        cur_pitch: f32,
        emotion: EmotionId,
        profile: &EmotionProfile,
        organicity: f32,
    ) {
        self.saccade_count += 1;
        let roll = self.rng.next_f32();
        let org = clamp(organicity, 0.0, 1.3);
        let bias_x = profile.gaze_bias_x;
        let bias_y = profile.gaze_bias_y;

        if emotion == EmotionId::Fear {
            let side = if self.target_yaw > 0.08 {
                -1.0
            } else if self.target_yaw < -0.08 {
                1.0
            } else if self.rng.next_f32() < 0.5 {
                -1.0
            } else {
                1.0
            };
            self.target_yaw = side * self.rng.range(0.22, 0.62);
            self.target_pitch = self.rng.gauss() * 0.24 + bias_y;
            self.activity = ActivityCode::AnxiousDarting;
            self.next_fixation = time + self.rng.range(0.26, 0.78);
            return;
        }
        if emotion == EmotionId::Sadness {
            if roll < 0.82 {
                self.target_yaw = bias_x + self.rng.gauss() * 0.2;
                self.target_pitch = self.rng.range(0.18, 0.34);
                self.activity = ActivityCode::QuietDowncast;
            } else {
                self.target_yaw = self.rng.gauss() * 0.1;
                self.target_pitch = self.rng.range(0.04, 0.14);
                self.activity = ActivityCode::CalmlyObserving;
            }
            self.next_fixation = time + self.rng.range(2.8, 6.2);
            return;
        }
        if emotion == EmotionId::Sleepy && roll < 0.65 {
            self.target_yaw = self.rng.gauss() * 0.18;
            self.target_pitch = self.rng.range(0.08, 0.28) + bias_y * 0.5;
            self.activity = ActivityCode::Drowsy;
        } else if roll < 0.38 || matches!(emotion, EmotionId::Love | EmotionId::StronglyInLove) {
            self.target_yaw = self.rng.gauss() * (0.04 + org * 0.04) + bias_x;
            self.target_pitch = self.rng.gauss() * (0.03 + org * 0.03) + bias_y * 0.5;
            self.activity = match emotion {
                EmotionId::Love => ActivityCode::WarmGaze,
                EmotionId::StronglyInLove => ActivityCode::AdoringGaze,
                _ => ActivityCode::CalmlyObserving,
            };
        } else if roll < 0.76 {
            let side = if self.rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
            self.target_yaw = side * self.rng.range(0.24, 0.56);
            self.target_pitch = self.rng.gauss() * 0.18 + bias_y;
            self.activity = ActivityCode::LookingAround;
        } else {
            self.target_yaw = self.rng.gauss() * 0.22;
            self.target_pitch = self.rng.range(-0.22, 0.24) + bias_y;
            self.activity = ActivityCode::Autonomous;
        }

        let base_delay = self.rng.range(0.9, 2.9);
        let restlessness = if self.micro_restless {
            (profile.restlessness * (0.45 + org * 0.75)).max(0.18)
        } else {
            0.18
        };
        self.next_fixation = time + base_delay / restlessness;
        if h2(self.target_yaw - cur_yaw, self.target_pitch - cur_pitch) > 0.46
            && self.rng.next_f32() < 0.34 * org
        {
            self.pending_blink_at = time + self.rng.range(0.08, 0.24);
        }
    }
}
